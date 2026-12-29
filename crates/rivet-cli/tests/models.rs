//! `rivet models` tells what is wrong with the models of a project.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A project in a folder of its own, which is removed again.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let name = format!("rivet-models-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        let manifest = ("rivet.toml", "title = 'A'\nkind = '3d'\n");
        for (file, text) in files.iter().chain([&manifest]) {
            let path = folder.join(file);
            fs::create_dir_all(path.parent().expect("a folder")).expect("created");
            fs::write(path, text).expect("written");
        }
        Folder(folder)
    }

    fn models(&self, options: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rivet"));
        command.arg("models").arg(&self.0).args(options);
        command.output().expect("it runs")
    }

    /// What it prints, line by line.
    fn lines(&self) -> Vec<String> {
        let found = self.models(&[]);
        assert!(found.status.success(), "{found:?}");
        let text = String::from_utf8(found.stdout).expect("text");
        text.lines().map(str::to_owned).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const POINTS: &str = "point a -1 -1 -1\npoint b 1 -1 -1\npoint c 1 1 -1\npoint d -1 1 -1
point e -1 -1 1\npoint f 1 -1 1\npoint g 1 1 1\npoint h -1 1 1
";
const SIDES: &str = "face d c b a\nface g h e f\nface h d a e\nface c g f b\nface h g c d\n";

fn cube(color: &str, last: &str) -> String {
    let sides = format!("{SIDES}{last}").replace('\n', &format!(" {color}\n"));
    format!("{POINTS}{sides}")
}

#[test]
fn each_model_is_shown_with_its_mistakes() {
    let closed = cube("#ff0000", "face a b f e\n");
    let open = cube("#0000ff", "");
    let figure = "part body box/red.mesh 0 0 0\npart hat box/blue.mesh 1.5 0 0 on=body
move stand\npose 5\npose 5\nmove nod\npose 5 hat=0,90,0\n";
    let folder = Folder::new(
        "shown",
        &[
            ("box/red.mesh", &closed),
            ("box/blue.mesh", &open),
            ("doll.figure", figure),
            // What is in here is no part of the project.
            ("build/old.mesh", "nonsense"),
            (".hidden/old.mesh", "nonsense"),
            ("box/._red.mesh", "nonsense"),
        ],
    );
    let lines = folder.lines();
    let starts = [
        "box/blue.mesh: 5 faces, 4 open edges, 0.0% in the wrong order",
        "    line 9: no face goes on at the edge from `b` to `a`",
        "    line 10: ",
        "    line 11: ",
        "    line 12: ",
        "box/red.mesh: 6 faces, closed, 0.0% in the wrong order",
        "doll.figure: 11 faces, 2 poses, ",
    ];
    assert_eq!(lines.len(), starts.len(), "{lines:#?}");
    for (line, start) in lines.iter().zip(starts) {
        assert!(line.starts_with(start), "{line} is not {start}");
    }

    // The hat goes through the body, and is open.
    let failed = folder.models(&["--most", "0"]);
    assert!(!failed.status.success());
    let why = String::from_utf8(failed.stderr).expect("text");
    assert!(why.contains("in the wrong order are more than 0%"), "{why}");
    assert!(
        why.contains("`box/blue.mesh` is not a closed skin"),
        "{why}"
    );
}

#[test]
fn figures_that_are_right_pass_and_floors_may_be_open() {
    let closed = cube("#ff0000", "face a b f e\n");
    let floor = format!("{POINTS}face h g c d\n");
    let figure = "part body red.mesh 0 0 0\nmove stand\npose 5\n";
    let folder = Folder::new(
        "right",
        &[
            ("red.mesh", &closed),
            ("floor.mesh", &floor),
            ("doll.figure", figure),
        ],
    );
    let passed = folder.models(&["--most", "3"]);
    assert!(passed.status.success(), "{passed:?}");
}

#[test]
fn a_model_that_is_wrong_is_reported() {
    let folder = Folder::new("wrong", &[("a.mesh", "point a 0 0 0\nface a b c\n")]);
    let failed = folder.models(&[]);
    assert!(!failed.status.success());
    let why = String::from_utf8(failed.stderr).expect("text");
    assert!(why.contains("`a.mesh`, line 2"), "{why}");
    let empty = Folder::new("empty", &[]);
    assert_eq!(empty.lines(), ["there are no meshes and no figures"]);
}

#[test]
fn what_cannot_be_looked_at_does_not_pass() {
    let closed = cube("#ff0000", "face a b f e\n");
    let far = "part body red.mesh 0 0 0\npart hand red.mesh 3 0 0
move stand\npose 5\nmove reach\npose 5 hand=0,0,0,60,0,0\n";
    let folder = Folder::new("far", &[("red.mesh", &closed), ("far.figure", far)]);
    let first = &folder.lines()[0];
    let expected = "far.figure: 12 faces, 2 poses, 1 of them too large to be looked at, 0.0% in";
    assert!(first.starts_with(expected), "{first}");
    let failed = folder.models(&["--most", "3"]);
    assert!(!failed.status.success());
    let why = String::from_utf8(failed.stderr).expect("text");
    assert!(why.contains("far.figure: it is too large"), "{why}");
}

#[test]
fn parts_count_wherever_they_are() {
    // A figure may call any file a mesh, also one that is not listed.
    let open = cube("#ff0000", "");
    let figure = "part body open.MESH 0 0 0\nmove stand\npose 5\n";
    let folder = Folder::new("named", &[("open.MESH", &open), ("doll.figure", figure)]);
    assert_eq!(folder.lines().len(), 1);
    let failed = folder.models(&["--most", "3"]);
    assert!(!failed.status.success());
    let why = String::from_utf8(failed.stderr).expect("text");
    assert!(why.contains("`open.MESH` is not a closed skin"), "{why}");
}
