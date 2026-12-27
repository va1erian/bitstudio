//! `entity[C]` of an entity without `C`: the PC stops with an error that has a
//! position, and consoles check nothing.

mod common;

use common::{machine, project};
use rivet_machine::Pad;
use rivet_project::{MANIFEST, Target, Unsaved};

const DECLARED: &str = "struct Mark { at: Entity, hits: u8 = 7 }
struct Tag;
";

/// Runs `body` for one frame on the PC: what it logs, and why it stopped.
fn run(body: &str) -> (Vec<String>, Option<String>) {
    let source = format!("{DECLARED}on start {{\nlet e = spawn(Tag);\n{body}\n}}");
    let mut pc = machine(&source, &Unsaved::new(), Target::Pc);
    let error = pc.step([Pad(0); 2]).err().map(|error| error.0);
    (pc.take_log(), error)
}

/// Line 5 is the first of the body.
fn refused(body: &str, at: &str) {
    let (_, error) = run(body);
    let error = error.unwrap_or_else(|| panic!("{body} runs"));
    assert_eq!(error, format!("{at}: the entity has no `Mark`"), "{body}");
}

#[test]
fn reading_a_component_that_is_not_there_stops_the_pc() {
    refused("log(e[Mark].hits as i32);", "src/main.rv:5");
    refused(
        "log(1);\nlog(if e[Mark].at == e { 1 } else { 0 });",
        "src/main.rv:6",
    );
    // Removed, it is not there either, although its values still are.
    refused(
        "e.add(Mark { at: e, hits: 9 });\ne.remove(Mark);\nlog(e[Mark].hits as i32);",
        "src/main.rv:7",
    );
    // Nor is it on an entity that is gone.
    refused(
        "e.add(Mark { at: e });\ne.despawn();\nlog(e[Mark].hits as i32);",
        "src/main.rv:7",
    );
}

#[test]
fn writing_to_a_component_that_is_not_there_stops_the_pc() {
    refused("e[Mark].hits = 1;", "src/main.rv:5");
    refused("e[Mark].hits += 1;", "src/main.rv:5");
}

#[test]
fn the_parts_of_a_vec_are_checked_like_any_field() {
    let files = Unsaved::from([(MANIFEST.into(), "title = \"T\"\nkind = \"3d\"\n".into())]);
    let failed = |given: &str, statement: &str| {
        let source = format!(
            "on start {{ let e = spawn({given}); let mut at = vec(1.0, 2.0, 3.0);
            {statement} log(at.y as i32); }}"
        );
        let mut pc = machine(&source, &files, Target::Pc3d);
        pc.step([Pad(0); 2]).err().map(|error| error.0)
    };
    for statement in [
        "at = e[Pos].at;",
        "at.y = e[Pos].at.y;",
        "e[Pos].at = at;",
        "e[Pos].at += at;",
        "e[Pos].at.z = 1.0;",
    ] {
        let stopped = failed("Turn", statement).expect(statement);
        assert_eq!(stopped, "src/main.rv:2: the entity has no `Pos`");
        assert_eq!(failed("Pos", statement), None, "{statement}");
    }
}

#[test]
fn an_assignment_checks_after_what_is_on_its_right() {
    let source = |start: &str, statement: &str| {
        format!(
            "{DECLARED}fn strip(e: Entity) -> u8 {{ e.remove(Mark); 1 }}
            fn ensure(e: Entity) -> u8 {{ e.add(Mark {{ at: e }}); 3 }}
            on start {{ let e = spawn({start}); {statement} log(5); }}"
        )
    };
    let failed = |source: String| {
        let mut pc = machine(&source, &Unsaved::new(), Target::Pc);
        pc.step([Pad(0); 2]).is_err()
    };
    assert!(failed(source(
        "Mark { at: none }",
        "e[Mark].hits = strip(e);"
    )));
    assert!(failed(source(
        "Mark { at: none }",
        "e[Mark].hits += strip(e);"
    )));
    assert!(!failed(source("Tag", "e[Mark].hits = ensure(e);")));
    assert!(!failed(source("Tag", "e[Mark].hits += ensure(e);")));
}

#[test]
fn a_component_that_is_there_is_read_and_written() {
    let body = "log(if e.has(Mark) && e[Mark].hits == 0 { 1 } else { 0 });
        e.add(Mark { at: e });
        e[Mark].hits += 1;
        log(e[Mark].hits as i32);
        log(if e.has(Mark) && e[Mark].at == e { 1 } else { 0 });
        let gone: Entity = none;
        if gone.has(Mark) && gone[Mark].hits == 0 { log(5); }";
    let (log, error) = run(body);
    assert_eq!(error, None);
    assert_eq!(log, ["0", "8", "1"]);
}

#[test]
fn none_is_still_an_index_out_of_range() {
    let (_, error) = run("let gone: Entity = none;\nlog(gone[Mark].hits as i32);");
    let error = error.expect("it stops");
    assert!(
        error.starts_with("src/main.rv:6: index 65535 is out of range"),
        "{error}"
    );
}

/// The check is the only thing that fails, so a program without it pays nothing.
#[test]
fn consoles_check_nothing() {
    let source = format!("{DECLARED}on start {{ let e = spawn(Tag); log(e[Mark].hits as i32); }}");
    let mut files = Unsaved::new();
    files.insert("src/main.rv".into(), source.into());
    for target in Target::FLAT {
        let program = project(&files).check(target, &files).expect("no problems");
        let checks = program
            .to_string()
            .contains("fail \"the entity has no `Mark`\"");
        assert_eq!(checks, !target.is_console(), "{target:?}");
    }
}

/// `touching` reads `Pos` and `Hitbox` in the library.
#[test]
fn touching_needs_a_hitbox() {
    let (_, error) =
        run("e.add(Pos { x: 0.0, y: 0.0 });\nlog(if touching(e, e) { 1 } else { 0 });");
    let error = error.expect("it stops");
    assert_eq!(error, "src/main.rv:6: the entity has no `Hitbox`");
}
