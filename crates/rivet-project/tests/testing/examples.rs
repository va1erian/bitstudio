//! The tests of the examples, and that builds have nothing of any test.

use crate::{Folder, GAME};
use rivet_pc::debug::TestOptions;
use rivet_project::{Project, TEMPLATES, Unsaved, run_tests};
use std::path::Path;

#[test]
fn the_tests_of_the_examples_pass() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let folders = std::fs::read_dir(examples).expect("the examples");
    let mut tested = 0;
    for folder in folders {
        let folder = folder.expect("an entry").path();
        let Ok(project) = Project::open(&folder) else {
            continue;
        };
        if !project.has_tests() {
            continue;
        }
        let image = project.build_tests();
        let image = image.unwrap_or_else(|p| panic!("{}: {p:#?}", folder.display()));
        let reports = run_tests(&image, None, &TestOptions::default());
        let failed = reports.iter().filter(|report| report.failure.is_some());
        let failed: Vec<String> = failed.map(ToString::to_string).collect();
        assert!(
            failed.is_empty(),
            "{}:\n{}",
            folder.display(),
            failed.join("\n")
        );
        tested += reports.len();
    }
    assert!(tested > 0, "no example has tests");
}

#[test]
fn the_examples_and_templates_have_no_leftovers() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let folders = std::fs::read_dir(examples).expect("the examples");
    let examples = folders.filter_map(|folder| Project::open(folder.ok()?.path()).ok());
    let mut checked = 0;
    let mut check = |project: &Project| {
        assert_eq!(project.warnings(&Unsaved::new()), Ok(Vec::new()));
        checked += 1;
    };
    examples.for_each(|project| check(&project));
    for template in TEMPLATES {
        let folder = Folder::with(&[]);
        std::fs::remove_dir_all(&folder.0).expect("removed");
        check(&template.create(&folder.0, "A game").expect("created"));
    }
    assert!(checked > TEMPLATES.len(), "there are no examples");
}

/// The games of a project are the same to the byte with tests, and with broken ones.
#[test]
fn builds_have_nothing_of_the_tests() {
    let built = |tests: Option<&str>| {
        let mut files = vec![("src/main.rv", GAME)];
        files.extend(tests.map(|text| ("tests/main.rv", text)));
        let folder = Folder::with(&files);
        let project = folder.project();
        let targets = project.manifest.targets.list().iter();
        let games = targets.map(|&target| project.build(target).expect("it builds").bytes);
        games.collect::<Vec<_>>()
    };
    let without = built(None);
    assert_eq!(without.len(), 3);
    let tests = "let mut mine: [u16; 99] = [7; 99]; fn f() { earn(9); }
        test \"t\" { f(); press(a); expect(mine[3] == 7 && said == \"something new\"); }";
    assert!(built(Some(tests)) == without, "the tests are in a build");
    assert!(built(Some("test")) == without, "a build reads the tests");
}

/// `check` of a target sees the game only; `warnings` sees both.
#[test]
fn tests_are_checked_on_their_own() {
    let folder = Folder::with(&[
        ("src/main.rv", GAME),
        ("tests/main.rv", "test \"t\" { f(); }"),
    ]);
    let project = folder.project();
    for &target in project.manifest.targets.list() {
        assert!(project.check(target, &Unsaved::new()).is_ok());
    }
    assert!(project.warnings(&Unsaved::new()).is_err());
    let fixed = Unsaved::from([("tests/main.rv".to_owned(), b"test \"t\" {}".to_vec())]);
    assert!(project.warnings(&fixed).is_ok());
}
