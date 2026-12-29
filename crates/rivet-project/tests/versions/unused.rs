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

/// A figure that lacks a movement is told on whichever machine it is, and once.
#[test]
fn a_figure_that_cannot_do_something_is_told_for_each_machine() {
    let spawn =
        |does: &str| format!("spawn(Figure {{ figure: MAN, plays: movement(\"{does}\") }});");
    let main = format!(
        "let MAN = figure(\"man.figure\"); let DOG = figure(\"dog.figure\");
on start {{ spawn(Figure {{ figure: DOG }}); act();
{}
}}",
        spawn("bark")
    );
    let files = [
        ("rivet.toml", "title = \"T\"\nkind = \"3d\"\n".to_owned()),
        ("man.figure", "part a 0 0 0\nmove stand\npose 1\n".into()),
        (
            "dog.figure",
            "part a 0 0 0\nmove bark\npose 1\nmove bite\npose 1\n".into(),
        ),
        ("src/main.rv", main),
        ("src/act.rv", format!("fn act() {{ {} }}", spawn("stand"))),
        (
            "src/act.ps1.rv",
            format!("fn act() {{ {} }}", spawn("bite")),
        ),
    ];
    let folder = Folder::with(&files.each_ref().map(|(name, text)| (*name, text.as_str())));
    let said = |at: &str, lacks: &str| {
        format!("{at}: warning: `MAN` has no movement `{lacks}`, so it does its first one, `stand`")
    };
    let wanted = [
        said("src/main.rv:3:36", "bark"),
        said("src/act.ps1.rv:1:47", "bite"),
    ];
    assert_eq!(folder.unused(), wanted);
}
