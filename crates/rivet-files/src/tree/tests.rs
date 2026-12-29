use super::*;

/// The paths of the tree, folders with a `/` at the end.
fn paths() -> Vec<String> {
    let all = everything().into_iter();
    all.map(|change| match change {
        Change::Folder(path) => path + "/",
        Change::File(path, _) | Change::Gone(path) => path,
    })
    .collect()
}

fn kind<T: std::fmt::Debug>(result: Result<T>) -> ErrorKind {
    result.unwrap_err().kind()
}

#[test]
fn files_are_written_read_and_listed() {
    create_dir_all("/a/b").unwrap();
    write("/a/b/x.txt", "x").unwrap();
    write("a/./y.txt", "why").unwrap();
    write("a/b/../y.txt", "y").unwrap();
    // Between `a/` and what is in it, by its bytes.
    write("a!", "").unwrap();
    assert_eq!(read_to_string("a/y.txt").unwrap(), "y");
    let list = |path: &str| -> Vec<_> {
        let entries = read_dir(path).unwrap().map(Result::unwrap);
        entries
            .map(|e| (e.path(), e.file_type().unwrap().is_dir()))
            .collect()
    };
    assert_eq!(
        list("/a"),
        [("/a/b".into(), true), ("/a/y.txt".into(), false)]
    );
    assert_eq!(list("/"), [("/a".into(), true), ("/a!".into(), false)]);
    assert_eq!(metadata("a/b/x.txt").unwrap().len(), 1);
    assert!(metadata("/").unwrap().is_dir());
}

#[test]
fn what_std_refuses_is_refused() {
    write("file", "1").unwrap();
    create_dir_all("full").unwrap();
    write("full/file", "2").unwrap();
    assert_eq!(kind(read("none")), ErrorKind::NotFound);
    assert_eq!(kind(read("full")), ErrorKind::IsADirectory);
    assert_eq!(kind(write("none/x", "")), ErrorKind::NotFound);
    assert_eq!(kind(write("full", "")), ErrorKind::IsADirectory);
    assert_eq!(kind(write("", "")), ErrorKind::InvalidInput);
    assert_eq!(kind(create_dir_all("file/x")), ErrorKind::NotADirectory);
    assert_eq!(kind(remove_dir("full")), ErrorKind::DirectoryNotEmpty);
    assert_eq!(kind(remove_file("full")), ErrorKind::IsADirectory);
    assert_eq!(
        kind(create_new(Path::new("file"), b"")),
        ErrorKind::AlreadyExists
    );
    assert_eq!(kind(rename("full", "file")), ErrorKind::AlreadyExists);
    assert_eq!(kind(rename("full", "full/inside")), ErrorKind::InvalidInput);
    assert_eq!(kind(read_dir("file")), ErrorKind::NotFound);
    write("bad", [0xff]).unwrap();
    assert_eq!(kind(read_to_string("bad")), ErrorKind::InvalidData);
    assert_eq!(paths(), ["bad", "file", "full/", "full/file"]);
}

#[test]
fn a_folder_moves_with_all_it_holds() {
    create_dir_all("a/b").unwrap();
    write("a/b/x", "x").unwrap();
    write("ab", "stays").unwrap();
    rename("a", "c").unwrap();
    assert_eq!(paths(), ["ab", "c/", "c/b/", "c/b/x"]);
    rename("ab", "c/b/x").unwrap();
    assert_eq!(read_to_string("c/b/x").unwrap(), "stays");
    remove_dir_all("c").unwrap();
    assert_eq!(paths(), [""; 0]);
}

/// What a worker is told, and what storage is.
#[test]
fn changes_make_the_same_tree_elsewhere() {
    write("old", "1").unwrap();
    let mut told = take_changes();
    create_dir_all("a/b").unwrap();
    write("a/b/x", "x").unwrap();
    rename("a", "c").unwrap();
    remove_file("old").unwrap();
    told.extend(take_changes());
    assert!(take_changes().is_empty());
    let here = everything();
    let there = std::thread::spawn(move || {
        told.into_iter().for_each(apply);
        assert!(take_changes().is_empty(), "nothing is told back");
        everything()
    });
    assert_eq!(there.join().unwrap(), here);
}

#[test]
fn changes_from_elsewhere_need_not_make_sense() {
    write("file", "").unwrap();
    apply(Change::Gone("none".into()));
    apply(Change::File("file/x".into(), Vec::new()));
    apply(Change::File("new/deep/x".into(), Vec::new()));
    apply(Change::Folder(String::new()));
    assert_eq!(paths(), ["file", "new/", "new/deep/", "new/deep/x"]);
}

#[test]
fn the_first_change_is_told() {
    thread_local!(static TOLD: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    on_change(|| TOLD.set(TOLD.get() + 1));
    write("a", "").unwrap();
    write("b", "").unwrap();
    assert_eq!(TOLD.get(), 1);
    take_changes();
    apply(Change::Gone("a".into()));
    assert_eq!(TOLD.get(), 1);
    remove_file("b").unwrap();
    assert_eq!(TOLD.get(), 2);
}
