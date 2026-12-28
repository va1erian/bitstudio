//! What tests may not have, with the place of each mistake.

use crate::{Folder, GAME, lines};
use rivet_project::{Target, Unsaved};

/// The problems of a file of tests, each on one line.
fn problems(tests: &str) -> Vec<String> {
    let folder = Folder::with(&[("src/main.rv", GAME), ("tests/main.rv", tests)]);
    let problems = folder.project().warnings(&Unsaved::new());
    lines(&problems.expect_err(tests))
}

#[test]
fn mistakes_have_a_place() {
    for (tests, wanted) in [
        (
            "test \"a\" {}\ntest \"a\" {}",
            "tests/main.rv:2:6: there is already a test \"a\"",
        ),
        (
            "test \"\" {}",
            "tests/main.rv:1:6: a test's name says what holds",
        ),
        ("test \"a\"", "tests/main.rv:1:9: expected `{`"),
        (
            "test \"a\" { expect(); }",
            "tests/main.rv:1:12: `expect` takes one condition, not 0",
        ),
        (
            "test \"a\" { expect(1, 2); }",
            "tests/main.rv:1:12: `expect` takes one condition, not 2",
        ),
        (
            "test \"a\" { expect(party.gold); }",
            "tests/main.rv:1:19: expected `bool`",
        ),
        (
            "test \"a\" { expect(party.silver == 1); }",
            "tests/main.rv:1:25: ",
        ),
        (
            "test \"a\" { press(); }",
            "tests/main.rv:1:12: `press` takes buttons: `up`",
        ),
        (
            "test \"a\" { hold(x); }",
            "tests/main.rv:1:17: expected a button: `up`",
        ),
        (
            "test \"a\" { mash(pad3.a); }",
            "tests/main.rv:1:17: expected a button: `up`",
        ),
        (
            "test \"a\" { press(select); }",
            "tests/main.rv:1:18: expected a button: `up`, `down`, `left`, `right`, `a`, `b`, `c` or `start`, or one of the second pad",
        ),
        (
            "test \"a\" { release(1); }",
            "tests/main.rv:1:20: expected a button: `up`",
        ),
        ("test \"a\" { wait(); }", "tests/main.rv:1:12: `wait` takes"),
        ("test \"a\" { nothing(); }", "tests/main.rv:1:12: "),
        (
            "fn press() {}",
            "tests/main.rv:1:4: `press` is a word of tests",
        ),
        (
            "system s {}",
            "tests/main.rv:1:8: a file of tests cannot have a system",
        ),
        (
            "on start {}",
            "tests/main.rv:1:4: a file of tests cannot have `on`",
        ),
        (
            "fn happened();",
            "tests/main.rv:1:4: a file of tests cannot have an event",
        ),
        (
            "@place fn a(x: i16, y: i16) {}",
            "tests/main.rv:1:11: a file of tests cannot have `@place`",
        ),
        (
            "let A = tiles(\"a.png\");",
            "tests/main.rv:1:5: a file of tests cannot have an asset",
        ),
    ] {
        let problems = problems(tests);
        assert!(
            problems.iter().any(|p| p.starts_with(wanted)),
            "{tests}: {problems:#?}"
        );
    }
}

#[test]
fn a_test_cannot_be_part_of_the_game() {
    let game = format!("{GAME}\ntest \"a\" {{}}");
    let folder = Folder::with(&[("src/main.rv", &game)]);
    let problems = folder.project().check(Target::Pc, &Unsaved::new());
    let problems = lines(&problems.expect_err("it is refused"));
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(problems[0].contains("a test cannot be among the sources of the game"));
    assert!(problems[0].contains("tests/main.rv"));
}

/// The words of tests are no part of the language elsewhere.
#[test]
fn a_game_cannot_expect() {
    for call in ["expect(true);", "press(a);", "mash(a);"] {
        let folder = Folder::with(&[("src/main.rv", &format!("fn f() {{ {call} }}"))]);
        let problems = folder.project().check(Target::Pc, &Unsaved::new());
        assert!(lines(&problems.expect_err(call))[0].starts_with("src/main.rv:1:10: "));
    }
}

#[test]
fn a_project_without_tests_is_told_where_they_go() {
    for files in [
        &[("src/main.rv", GAME)][..],
        &[("src/main.rv", GAME), ("tests/a.txt", "")],
    ] {
        let folder = Folder::with(files);
        let problems = lines(&folder.project().build_tests().expect_err("there are none"));
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].contains("the project has no tests"),
            "{problems:?}"
        );
        assert!(problems[0].contains("`tests/main.rv`"), "{problems:?}");
    }
}

/// Whatever kind of thing has the name, the test is told, and nothing is said of the game.
#[test]
fn names_of_the_game_are_taken() {
    let sound = "sound BEEP { instrument: piano, notes: \"C4\" }";
    for (tests, name) in [
        ("fn frames() {}", "frames"),
        ("let party: i16 = 3;", "party"),
        ("let mut earn: i16 = 3;", "earn"),
        ("enum Purse { A }", "Purse"),
        ("struct Area { a: i16 }", "Area"),
        ("let mut BEEP: u8 = 0;", "BEEP"),
    ] {
        let folder = Folder::with(&[
            ("src/main.rv", GAME),
            ("src/a.snd", sound),
            ("tests/main.rv", tests),
        ]);
        let problems = folder.project().warnings(&Unsaved::new());
        let problems = lines(&problems.expect_err(tests));
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].starts_with("tests/main.rv:1:"), "{problems:?}");
        let wanted = format!("the game already has a `{name}`");
        assert!(problems[0].contains(&wanted), "{problems:?}");
    }
}

/// What is wrong with the files as such names the file and what to do.
#[test]
fn a_project_that_cannot_be_tested_is_told_why() {
    let test = ("tests/a.rv", "test \"a\" {}");
    let only_md = ("rivet.toml", "title = \"T\"\ntargets = [\"md\"]\n");
    let sound = (
        "tests/a.snd",
        "sound A { instrument: piano, notes: \"C4\" }",
    );
    for (file, wanted, help) in [
        (only_md, "rivet.toml: tests run on the PC", "add \"pc\""),
        (sound, "tests/a.snd: tests cannot have sounds", "`src`"),
    ] {
        let folder = Folder::with(&[("src/main.rv", GAME), test, file]);
        let problems = folder.project().warnings(&Unsaved::new());
        let problems = lines(&problems.expect_err(wanted));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with(wanted), "{problems:?}");
        assert!(problems[0].contains(help), "{problems:?}");
    }
}

/// Whatever is in the file, there is an answer.
#[test]
fn nonsense_is_an_error() {
    let deep = format!("test \"a\" {{ expect({}1); }}", "(".repeat(20_000));
    let long = format!(
        "test \"a\" {{ expect(true{}); }}",
        " && true".repeat(20_000)
    );
    for tests in [
        "test \"",
        "test \"a",
        "test \"a\" {",
        "test \"a\" { expect(",
        "\u{0}",
        &deep,
        &long,
    ] {
        assert!(!problems(tests).is_empty());
    }
}

/// A folder for tests that has none yet is no mistake, but running them is.
#[test]
fn a_folder_without_tests_has_none() {
    let folder = Folder::with(&[("src/main.rv", GAME), ("tests/notes.txt", "to do")]);
    assert!(!folder.project().has_tests());
    let problems = folder.project().build_tests().expect_err("there are none");
    assert!(lines(&problems)[0].contains("the project has no tests"));
    folder.write("tests/deep/a.rv", "test \"t\" {}");
    assert!(folder.project().has_tests());
}
