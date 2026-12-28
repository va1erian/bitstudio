//! What a report tells of a run that is long, and of values that are.

use rivet_pc::debug::{Path, Report, TestOptions};
use rivet_project::run_tests;

use super::super::image;

fn watched(game: &str, tests: &str, path: &str) -> Report {
    let options = TestOptions {
        watch: vec![Path::parse(path).expect("a path")],
        ..TestOptions::default()
    };
    run_tests(&image(game, tests), None, &options).remove(0)
}

#[test]
fn the_last_notes_are_kept() {
    let game = "let mut n: i16 = 0; system count { n += 1; }";
    let report = watched(game, "test \"t\" { wait(10005); expect(n == 0); }", "n");
    assert_eq!((report.notes.len(), report.left_out), (10_000, 6));
    let last = report.notes.last().expect("notes");
    assert_eq!((last.frame, last.text.as_str()), (10_005, "n = 10005"));
    let text = report.to_string();
    let told = "\n    (6 earlier lines are left out)\n    frame 6: n = 6\n";
    assert!(text.contains(told));
}

#[test]
fn long_arrays_are_watched_to_their_end() {
    let game = "let mut long: [i16; 300] = [0; 300];
        struct Bag { many: [i16; 260] = [0; 260], one: i16 = 0 }
        let mut bag = Bag {};
        let mut all: bool = false;
        system count {
            long[280] += 1;
            bag.many[259] -= 1;
            bag.one = 5;
            if all { for i in 0..300 { long[i] = 9; } }
        }";
    let texts = |tests, path| -> Vec<String> {
        let notes = watched(game, tests, path).notes;
        notes.into_iter().map(|note| note.text).collect()
    };
    let notes = texts("test \"t\" { wait(2); }", "long");
    assert!(notes[0].ends_with(", 0, 0, and 44 more]"), "{}", notes[0]);
    assert_eq!(notes[1..], ["long[280] = 1", "long[280] = 2"]);
    let notes = texts("test \"t\" { wait(2); }", "bag");
    assert_eq!(notes.len(), 4);
    assert!(
        notes[1].ends_with(", and 4 more], one: 5 }"),
        "{}",
        notes[1]
    );
    assert_eq!(notes[2..], ["bag.many[259] = -1", "bag.many[259] = -2"]);
    let notes = texts("test \"t\" { all = true; wait(1); }", "long");
    assert!(notes[2].starts_with("long[256] = 9, long[257] = 9, "));
    assert!(notes[2].ends_with(", long[263] = 9, and 36 more"));
}
