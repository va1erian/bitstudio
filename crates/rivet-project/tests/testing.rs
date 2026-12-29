//! Tests that are written in Rivet: what they can do, how they fail, what is refused, and
//! that a built game knows nothing of them.

mod testing {
    mod buttons;
    mod examples;
    mod refused;
    mod shots;
    mod watching;
}

use rivet_machine::headless::{self, Options};
use rivet_machine::script::Script;
use rivet_pc::debug::{Failure, Path, Report, TestImage, TestOptions, Watched};
use rivet_project::{MANIFEST, Problem, Project, run_tests};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// A new project in a folder that is removed in the end.
struct Folder(PathBuf);

impl Folder {
    /// One with these files.
    fn with(files: &[(&str, &str)]) -> Folder {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let id = (std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let root = std::env::temp_dir().join(format!("rivet-testing-{}-{}", id.0, id.1));
        let _ = std::fs::remove_dir_all(&root);
        let folder = Folder(root);
        folder.write(MANIFEST, "title = \"T\"\n");
        for (name, text) in files {
            folder.write(name, text);
        }
        folder
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("it is made");
        std::fs::write(file, text).expect("it is written");
    }

    fn project(&self) -> Project {
        Project::open(&self.0).expect("a manifest")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lines(problems: &[Problem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

/// A game with tests, both on one line or more.
fn image(game: &str, tests: &str) -> TestImage {
    let folder = Folder::with(&[("src/main.rv", game), ("tests/main.rv", tests)]);
    let image = folder.project().build_tests();
    image.unwrap_or_else(|problems| panic!("{:#?}", lines(&problems)))
}

fn run(game: &str, tests: &str) -> Vec<Report> {
    run_tests(&image(game, tests), None, &TestOptions::default())
}

/// Runs tests that all have to pass.
fn passes(game: &str, tests: &str) {
    let reports = run(game, tests);
    assert!(!reports.is_empty());
    for report in reports {
        assert!(report.failure.is_none(), "{report}");
    }
}

/// How the only test fails, and in which frame.
fn fails(game: &str, tests: &str) -> (Failure, u32) {
    let mut reports = run(game, tests);
    let report = reports.pop().expect("a test");
    assert!(reports.is_empty());
    let frames = report.frames;
    (report.failure.expect("it fails"), frames)
}

/// A game that counts what its buttons do, and has things to compare.
const GAME: &str = "
    enum Area { Village, Cave }
    struct Purse { gold: i32 = 30 }
    let mut party = Purse {};
    let mut here = Area::Village;
    let mut frames: u16 = 0;
    let mut presses: u16 = 0;
    let mut presses2: u16 = 0;
    let mut held: u16 = 0;
    let mut started: bool = false;
    let mut speed: fix = 1.5;
    let mut said: text = \"hello\";
    on start { started = true; }
    system count {
        frames += 1;
        if pad.pressed.a { presses += 1; }
        if pad2.pressed.a { presses2 += 1; }
        if pad.up { held += 1; }
    }
    fn earn(more: i32) { party.gold += more; }
    fn three_lines() { for i in 0..3 { wait_for_a(); } }
    fn wait_for_a() { loop { wait(1); if pad.pressed.a { return; } } }
";

#[test]
fn a_test_calls_the_game_and_presses_its_buttons() {
    passes(
        GAME,
        "test \"it calls functions\" { earn(12); expect(party.gold == 42); }
        test \"wait lets frames pass\" { wait(5); expect(frames == 5); wait(1); expect(frames == 6); }
        test \"press is down for one frame\" { press(a); press(a); expect(presses == 2 && frames == 4); }
        test \"hold stays down\" { hold(up); wait(7); release(up); wait(3); expect(held == 7); }
        test \"hold is one press\" { hold(a, up); wait(5); expect(presses == 1 && held == 5); }
        test \"mash is many\" { mash(a); wait(10); release(a); wait(10); expect(presses == 5); }
        test \"mash begins with a press\" { wait(1); mash(a); wait(1); expect(presses == 1); }
        test \"there is a second pad\" { press(pad2.a); expect(presses == 0 && presses2 == 1); }",
    );
}

#[test]
fn a_test_waits_for_what_the_game_does() {
    passes(
        GAME,
        "test \"a call that waits returns when it is done\" { mash(a); three_lines(); expect(presses == 3); }
        test \"a script runs beside the test\" {
            run(three_lines);
            wait(3);
            expect(script.running && presses == 0);
            while script.running { press(a); }
            expect(presses == 3);
        }
        test \"a script of the tests presses buttons\" {
            run(helper);
            wait(1);
            expect(script.running);
            wait(9);
            expect(presses == 1 && !script.running);
        }
        fn helper() { wait(2); press(a); }",
    );
}

/// Every test has a game of its own, which has not begun.
#[test]
fn tests_do_not_see_each_other() {
    passes(
        GAME,
        "let mut mine: u8 = 0;
        test \"one\" { expect(!started && party.gold == 30 && mine == 0); earn(1); mine = 1; wait(1); }
        test \"two\" { expect(!started && party.gold == 30 && mine == 0); earn(1); mine = 1; wait(1); }
        test \"three\" { start(); expect(started); }",
    );
}

/// A file of tests has words that hide the functions of the game, which still work in it.
#[test]
fn games_may_use_the_words_of_tests() {
    passes(
        "let mut test: u8 = 1;
        let mut held: u8 = 0;
        fn press(expect: u8) -> u8 { expect + test }
        fn hold(mash: u8) { held = press(mash); }
        fn release() { hold(4); }
        fn grip() { release(); }",
        "test \"names\" { grip(); expect(held == 5 && test == 1); press(a); }",
    );
}

#[test]
fn a_test_can_have_several_files() {
    let folder = Folder::with(&[
        ("src/main.rv", GAME),
        ("tests/b/deep.rv", "test \"deep\" { rich(); }"),
        (
            "tests/a.rv",
            "fn rich() { earn(LOT); expect(party.gold > 99); } let LOT: i32 = 70;",
        ),
    ]);
    let image = folder.project().build_tests().expect("it compiles");
    let reports = run_tests(&image, None, &TestOptions::default());
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].failure, None);
}

#[test]
fn a_failure_shows_both_sides() {
    for (condition, sides) in [
        ("here == Area::Cave", ["here = Area::Village", "Area::Cave"]),
        ("party.gold == 40", ["party.gold = 30", "40"]),
        ("speed > 2.0", ["speed = 1.5", "2.0"]),
        ("said == \"bye\"", ["said = \"hello\"", "\"bye\""]),
        ("frames + 1 == presses", ["frames + 1 = 1", "presses = 0"]),
        ("!started && party.gold < 7", ["party.gold = 30", "7"]),
    ] {
        let (failure, _) = fails(GAME, &format!("test \"t\" {{\n  expect({condition});\n}}"));
        assert_eq!(failure.sides, sides, "{condition}");
        let failed = condition.rsplit("&& ").next().expect("a part");
        assert_eq!(
            failure.message,
            format!("tests/main.rv:2: expect({failed})")
        );
    }
}

#[test]
fn a_failure_tells_the_frame_and_who_called() {
    let tests = "fn rich() {
            expect(party.gold == 40);
        }
        test \"t\" {
            wait(3);
            rich();
        }";
    let (failure, frame) = fails(GAME, tests);
    assert_eq!(frame, 3);
    assert_eq!(failure.message, "tests/main.rv:2: expect(party.gold == 40)");
    assert_eq!(failure.calls, ["tests/main.rv:6"]);
    let (failure, _) = fails(GAME, "test \"t\" { expect(started); }");
    assert_eq!(failure.message, "tests/main.rv:1: expect(started)");
    assert!(failure.sides.is_empty() && failure.calls.is_empty());
}

#[test]
fn the_report_is_easy_to_read() {
    let reports = run(
        GAME,
        "test \"gold\" {\n wait(2);\n log(7);\n expect(party.gold == 40);\n}",
    );
    assert_eq!(
        reports[0].to_string(),
        "FAILED gold (2 frames)
    frame 2: log 7
    tests/main.rv:4: expect(party.gold == 40)
        left:  party.gold = 30
        right: 40
        in frame 2"
    );
}

/// A mistake of the game ends the test with its place, in the test's calls and in the game's
/// own frames.
#[test]
fn a_fault_of_the_game_fails_the_test() {
    let game = "let mut list: [u8; 3] = [0; 3];
let mut at: u16 = 9;
let mut broken: bool = false;
fn look() -> u8 { list[at] }
system look_too if broken { log(look() as i32); }";
    let (failure, _) = fails(game, "test \"t\" {\n look();\n}");
    assert!(
        failure
            .message
            .starts_with("the test stopped: src/main.rv:4: "),
        "{failure:?}"
    );
    assert_eq!(failure.calls, ["tests/main.rv:2"]);
    let (failure, frame) = fails(game, "test \"t\" {\n wait(2); broken = true; wait(9);\n}");
    assert!(
        failure
            .message
            .starts_with("the game stopped: src/main.rv:4: "),
        "{failure:?}"
    );
    assert_eq!(
        (failure.calls, frame),
        (vec!["src/main.rv:5".to_owned()], 3)
    );
}

#[test]
fn a_test_that_never_ends_fails() {
    let limits = TestOptions {
        frames: 50,
        budget: 100_000,
        ..TestOptions::default()
    };
    let failure = |game, tests| {
        let mut reports = run_tests(&image(game, tests), None, &limits);
        let report = reports.pop().expect("a test");
        (report.failure.expect("it fails"), report.frames)
    };
    let (endless, frames) = failure(GAME, "test \"t\" {\n loop { earn(1); }\n}");
    assert!(
        endless.message.starts_with("the test stopped: "),
        "{endless:?}"
    );
    assert_eq!(frames, 0);
    let (waits, frames) = failure(GAME, "test \"t\" {\n while !started { wait(1); }\n}");
    assert!(
        waits.message.contains("did not end within 50 frames"),
        "{waits:?}"
    );
    assert_eq!(
        (waits.calls, frames),
        (vec!["tests/main.rv:2".to_owned()], 50)
    );
    let game = "let mut stuck: bool = false; system s if stuck { loop { stuck = true; } }";
    let (stuck, _) = failure(game, "test \"t\" { stuck = true; wait(1); }");
    assert!(
        stuck
            .message
            .starts_with("the game stopped: src/main.rv:1: "),
        "{stuck:?}"
    );
}

#[test]
fn values_are_watched_as_they_change() {
    let image = image(
        GAME,
        "test \"t\" { wait(2); earn(5); wait(3); here = Area::Cave; }",
    );
    let watch = ["party.gold", "here"].map(|path| Path::parse(path).expect("a path"));
    watch
        .iter()
        .for_each(|path| image.watches(path).expect("it is there"));
    let options = TestOptions {
        watch: watch.to_vec(),
        ..TestOptions::default()
    };
    let notes = run_tests(&image, None, &options).remove(0).notes;
    let notes: Vec<(u32, &str)> = notes.iter().map(|n| (n.frame, n.text.as_str())).collect();
    let expected = [
        (0, "party.gold = 30"),
        (0, "here = Area::Village"),
        (3, "party.gold = 35"),
        (5, "here = Area::Cave"),
    ];
    assert_eq!(notes, expected);
    let gone = Path::parse("party_gold").expect("a path");
    let message = image.watches(&gone).expect_err("there is none");
    assert!(
        message.contains("there is no global `party_gold`"),
        "{message}"
    );
}

/// A game that is played without a test can be watched too.
#[test]
fn a_played_game_is_watched() {
    let folder = Folder::with(&[("src/main.rv", GAME)]);
    let game = || folder.project().build_debug().expect("it builds");
    let paths = ["started", "presses"].map(|path| Path::parse(path).expect("a path"));
    let mut machine = Watched::new(game(), &paths).expect("they are there");
    let options = Options {
        frames: 30,
        script: Script::parse("3 1 a\n4 1 none").expect("a script"),
        ..Options::default()
    };
    let log = headless::run(&mut machine, &options).expect("it runs").log;
    assert_eq!(
        log,
        [
            "frame 0: started = true",
            "frame 0: presses = 0",
            "frame 3: presses = 1"
        ]
    );
    let gone = [Path::parse("gone").expect("a path")];
    assert!(Watched::new(game(), &gone).is_err());
}

/// What a condition does is done once, also when it is shown.
#[test]
fn a_condition_is_computed_once() {
    let game = "let mut n: i16 = 4; fn next() -> i16 { n += 1; n }";
    passes(game, "test \"t\" { expect(next() == 5 && next() == 6); }");
    let (failure, _) = fails(game, "test \"t\" { expect(next() == 9); }");
    assert_eq!(failure.sides, ["next() = 5", "9"]);
}

#[test]
fn a_script_can_expect_too() {
    let tests = "fn quick() { wait(4); expect(party.gold == 1); }
test \"t\" { run(quick); wait(9); }";
    let (failure, frame) = fails(GAME, tests);
    assert_eq!(failure.message, "tests/main.rv:1: expect(party.gold == 1)");
    assert_eq!(frame, 5);
}

#[test]
fn games_in_space_are_tested_the_same_way() {
    let game = "let mut at: vec = vec(1.0, 2.0, 3.0); let mut maps: i16 = 0;
system rise { at.y += 0.5; if pad.pressed.a { at = vec(0.0, 0.0, 0.0); } }
system look { if pad.l && pad.pressed.select { maps += 1; } }";
    let tests = "test \"it rises\" { wait(2); expect(at == vec(1.0, 3.0, 3.0)); }
test \"it does not\" {\n wait(1); expect(at == vec(1.0, 2.0, 3.0)); }
test \"all buttons\" { hold(l); press(select); release(l); press(select, pad2.y); expect(maps == 1); }";
    let folder = Folder::with(&[
        (MANIFEST, "title = \"T\"\nkind = \"3d\"\n"),
        ("src/main.rv", game),
        ("tests/main.rv", tests),
    ]);
    let image = folder.project().build_tests();
    let image = image.unwrap_or_else(|problems| panic!("{:#?}", lines(&problems)));
    let reports = run_tests(&image, None, &TestOptions::default());
    assert_eq!(reports[0].failure, None);
    let failure = reports[1].failure.as_ref().expect("it fails");
    assert_eq!(
        failure.sides,
        ["at = vec(1.0, 2.5, 3.0)", "vec(1.0, 2.0, 3.0)"]
    );
    assert_eq!(reports[2].failure, None);
}

#[test]
fn a_filter_chooses_by_name() {
    let image = image(
        GAME,
        "test \"The Captain\" {} test \"a captain again\" {} test \"else\" {}",
    );
    let names = |filter| -> Vec<String> {
        let reports = run_tests(&image, filter, &TestOptions::default());
        reports.into_iter().map(|report| report.name).collect()
    };
    assert_eq!(names(None), ["The Captain", "a captain again", "else"]);
    assert_eq!(names(Some("CAPTAIN")), ["The Captain", "a captain again"]);
    assert!(names(Some("nobody")).is_empty());
}
