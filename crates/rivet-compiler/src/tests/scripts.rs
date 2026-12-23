//! Scripts, which wait while the world goes on.

use super::{logs, messages, run_with};

#[test]
fn a_script_waits_while_systems_run() {
    let source = "system s { log(1); if screen.ticks == 1 { run(talk); } }
        script talk { log(100); wait(2); log(200); }";
    assert_eq!(run_with(source, 4, &[]).logs, [1, 100, 1, 1, 200, 1]);
}

#[test]
fn a_script_is_running_until_its_successor_ends() {
    let source = "system s { log(script.running as i32); if screen.ticks == 2 { run(first); } }
        script first { wait(1); run(second); }
        script second { wait(1); }";
    assert_eq!(run_with(source, 5, &[]).logs, [0, 0, 1, 1, 0]);
}

#[test]
fn scripts_wait_for_their_turn() {
    let source =
        "script a { log(1); run(c); wait(1); log(2); } script b { log(3); } script c { log(4); }
        start { run(a); run(b); for i in 0..20 { run(none); } }";
    assert_eq!(run_with(source, 4, &[]).logs, [1, 2, 3, 4]);
    let many = "script a { log(1); } start { for i in 0..20 { run(a); } }";
    assert_eq!(run_with(many, 4, &[]).logs, [1; 8], "eight fit");
}

#[test]
fn scripts_are_values_and_can_be_called() {
    let source = "component Talk { what: script }
        const ALL: [script; 3] = [none, hello, both];
        resource last: script = hello;
        script hello { log(5); }
        script both { hello(); say(6); }
        fn say(n: i32) { wait(1); log(n); }
        start {
            let e = spawn (Talk { what: ALL[2] });
            log((ALL[0] == none) as i32); log((last == hello) as i32);
            wait(1);
            run(e[Talk].what);
        }";
    assert_eq!(run_with(source, 3, &[]).logs, [1, 1, 5, 6]);
}

#[test]
fn nothing_happens_when_there_is_no_script() {
    let source = "script unused { } system s { run(none); log(script.running as i32); }";
    assert_eq!(run_with(source, 2, &[]).logs, [0, 0]);
}

#[test]
fn a_system_cannot_wait() {
    let direct = messages("system s { wait(1); }");
    assert_eq!(direct, ["a system cannot wait: s calls wait"]);
    let far = messages("event E(); on E() { say(); } fn say() { wait(1); } system s { emit E(); }");
    assert_eq!(
        far,
        ["a system cannot wait: s calls on E calls say calls wait"]
    );
}

#[test]
fn scripts_take_nothing_and_have_one_name() {
    assert_eq!(
        messages("script a { } script b { a(1); }"),
        ["`a` takes 0 values, not 1"]
    );
    assert_eq!(
        messages("script a { } fn a() { }"),
        ["`a` is already declared"]
    );
}

#[test]
fn texts_can_be_read_letter_by_letter() {
    let body = "let t = \"Hi!\"; log(t.len() as i32); log(t.at(1) as i32); log(t.at(3) as i32);
        log((letter(t.at(0)) == letter(72)) as i32); front.put(0, 0, letter(65));";
    assert_eq!(logs("", body), [3, 105, 0, 1]);
}
