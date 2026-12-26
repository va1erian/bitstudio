//! Scripts: functions that are run later, and wait while the world goes on.
//! And events: functions whose bodies are written with `on`.

use super::{logs, messages, run_with, sound_messages, try_sounds};
use rivet_mir::Target;

#[test]
fn a_script_waits_while_systems_run() {
    let source = "system s { log(1); if screen.ticks == 1 { run(talk); } }
        fn talk() { log(100); wait(2); log(200); }";
    assert_eq!(run_with(source, 4, &[]).logs, [1, 100, 1, 1, 200, 1]);
}

#[test]
fn a_script_is_running_until_its_successor_ends() {
    let source = "system s { log(script.running as i32); if screen.ticks == 2 { run(first); } }
        fn first() { wait(1); run(second); }
        fn second() { wait(1); }";
    assert_eq!(run_with(source, 5, &[]).logs, [0, 0, 1, 1, 0]);
}

#[test]
fn scripts_wait_for_their_turn() {
    let source = "fn a() { log(1); run(c); wait(1); log(2); } fn b() { log(3); } fn c() { log(4); }
        on start { run(a); run(b); for i in 0..20 { run(none); } }";
    assert_eq!(run_with(source, 4, &[]).logs, [1, 2, 3, 4]);
    let many = "fn a() { log(1); } on start { for i in 0..20 { run(a); } }";
    assert_eq!(run_with(many, 4, &[]).logs, [1; 8], "eight fit");
}

#[test]
fn scripts_are_values_and_can_be_called() {
    let source = "struct Talk { what: script }
        let ALL: [script; 3] = [none, hello, both];
        let mut last: script = hello;
        fn hello() { log(5); }
        fn both() { hello(); say(6); }
        fn say(n: i32) { wait(1); log(n); }
        on start {
            let e = spawn(Talk { what: ALL[2] });
            log((ALL[0] == none) as i32); log((last == hello) as i32);
            wait(1);
            run(e[Talk].what);
        }";
    assert_eq!(run_with(source, 3, &[]).logs, [1, 1, 5, 6]);
}

#[test]
fn nothing_happens_when_there_is_no_script() {
    let source = "fn unused() { } system s { run(none); log(script.running as i32); }";
    assert_eq!(run_with(source, 2, &[]).logs, [0, 0]);
}

#[test]
fn a_system_cannot_wait() {
    let direct = messages("system s { wait(1); }");
    assert_eq!(direct, ["a system cannot wait: s calls wait"]);
    let far = messages("fn ping(); on ping { say(); } fn say() { wait(1); } system s { ping(); }");
    assert_eq!(
        far,
        ["a system cannot wait: s calls on ping calls say calls wait"]
    );
}

#[test]
fn scripts_take_nothing_and_have_one_name() {
    assert_eq!(
        messages("fn a() { } fn b() { a(1); }"),
        ["`a` takes 0 values, not 1"]
    );
    assert_eq!(
        messages("fn a() { } fn a() { }"),
        ["`a` is already declared"]
    );
}

#[test]
fn an_event_without_values_is_a_script_too() {
    let source = "fn ping(); on ping { log(1); } on ping { wait(1); log(2); }
        on start { run(ping); }";
    assert_eq!(run_with(source, 3, &[]).logs, [1, 2]);
}

#[test]
fn only_a_function_that_takes_and_gives_nothing_is_a_script() {
    for (source, wanted) in [
        (
            "fn f(a: u8) {} on start { run(f); }",
            "`f` takes values, so it is not a `script`",
        ),
        (
            "fn f() -> u8 { 1 } on start { run(f); }",
            "`f` gives a value, so it is not a `script`",
        ),
        (
            "fn f(a: u8); on start { run(f); }",
            "`f` takes values, so it is not a `script`",
        ),
        (
            "struct T { s: script = f } fn f(a: u8) {}",
            "`f` takes values, so it is not a `script`",
        ),
        ("fn f(a: u8) {} on start { log(f); }", "`f` is not a value"),
    ] {
        assert_eq!(messages(source), [wanted], "{source}");
    }
}

#[test]
fn every_body_of_the_start_runs_in_the_order_written() {
    let source = "on start { log(1); wait(1); log(2); } fn ping(); on start { log(3); ping(); }
        on ping { log(4); }";
    assert_eq!(run_with(source, 3, &[]).logs, [1, 2, 3, 4]);
}

#[test]
fn only_the_program_itself_starts() {
    let message = "`start` happens once, when the program begins; a program cannot call it";
    assert_eq!(messages("fn f() { start(); }"), [message]);
    assert_eq!(messages("on start { run(start); }"), [message]);
    for own in ["fn start() {}", "fn start();", "let start = 1;"] {
        assert_eq!(messages(own), ["`start` is part of the language"], "{own}");
    }
    assert_eq!(messages("on start(a) { }"), ["`start` has 0 values, not 1"]);
}

#[test]
fn nothing_else_can_be_called_start() {
    // Instruments have names of their own, apart from all others.
    assert!(try_sounds("instrument start { fm { noise: true } }", "", Target::Pc).is_ok());
    for own in [
        "struct start;",
        "enum start { A }",
        "let start = image(\"a.png\", 32, 8);",
        "let start = tiles(\"a.png\");",
        "let start = map(\"a.map\");",
        "let start = stage();",
    ] {
        let found = messages(own);
        assert!(
            found.contains(&"`start` is part of the language".to_string()),
            "{own}: {found:?}"
        );
    }
    for own in [
        "sound start { notes: \"C4\" }",
        "music start { track { notes: \"C4\" } }",
    ] {
        let found = sound_messages(own, "");
        assert_eq!(found, ["`start` is part of the language"], "{own}");
    }
}

#[test]
fn on_adds_only_to_a_function_without_a_body() {
    assert_eq!(
        messages("fn f() {} on f { }"),
        ["`f` already has a body, so `on` cannot add one"]
    );
    assert_eq!(messages("on nothing { }"), ["there is no event `nothing`"]);
    assert_eq!(
        messages("fn f() -> u8;"),
        ["a function without a body gives no result"]
    );
}

#[test]
fn texts_can_be_read_letter_by_letter() {
    let body = "let t = \"Hi!\"; log(t.len() as i32); log(t.at(1) as i32); log(t.at(3) as i32);
        log((letter(t.at(0)) == letter(72)) as i32); front.put(0, 0, letter(65));";
    assert_eq!(logs("", body), [3, 105, 0, 1]);
}
