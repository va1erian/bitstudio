//! What is told of names that nothing uses, in projects with files for certain machines.

use super::Folder;

#[test]
fn only_what_no_machine_uses_is_unused() {
    let folder = Folder::with(&[
        (
            "src/main.rv",
            "on start { veil(); }\nfn helps_md() { }\nfn idle() { }",
        ),
        (
            "src/veil.rv",
            "fn veil() { }\nfn tested() { }\nfn left() { }",
        ),
        (
            "src/veil.md.rv",
            "fn veil() { helps_md(); }\nfn tested() { }\nfn over() { }",
        ),
        ("tests/main.rv", "test \"a\" { tested(); }"),
    ]);
    let wanted = [
        "src/main.rv:3:4: warning: nothing uses the function `idle`",
        "src/veil.rv:3:4: warning: nothing uses the function `left`",
        "src/veil.md.rv:3:4: warning: nothing uses the function `over`",
    ];
    assert_eq!(folder.unused(), wanted);
}

/// A word of the tests says nothing of what the PC's game has too.
#[test]
fn the_words_of_tests_hide_nothing_in_common_files() {
    let folder = Folder::with(&[
        ("src/main.rv", "on start { let idle = 3; veil(); }"),
        ("src/veil.rv", "fn veil() { }"),
        ("src/veil.md.rv", "fn veil() { }"),
        (
            "tests/main.rv",
            "test \"a\" { let idle = 1; log(idle as i32); }",
        ),
    ]);
    let wanted = "src/main.rv:1:16: warning: nothing uses the variable `idle`";
    assert_eq!(folder.unused(), [wanted]);
}

#[test]
fn tests_may_name_what_the_version_of_the_pc_has_for_itself() {
    let folder = Folder::with(&[
        ("src/main.rv", "on start { veil(); }"),
        ("src/veil.rv", "fn veil() { }\nfn _size(x: i16) { }"),
        (
            "src/veil.pc.rv",
            "fn veil() { size(); }\nfn size() { }\nfn _size() { }",
        ),
        ("tests/main.rv", "test \"a\" { size(); _size(); }"),
    ]);
    assert_eq!(folder.unused(), [""; 0]);
}
