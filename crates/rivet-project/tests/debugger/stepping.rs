//! Steps through real code.

use crate::support::*;
use rivet_machine::Pad;
use rivet_pc::debug::{Debugger, Go, Outcome, Reason};

#[test]
fn over_a_call_and_into_the_next_system() {
    let mut vm = debugger();
    run_to(&mut vm, "call");
    assert_eq!(step(&mut vm, Go::Over), place("count", "shadow"));
    assert_eq!(step(&mut vm, Go::Over), place("count", "hit"));
    assert_eq!(step(&mut vm, Go::Over), place("count", "count-last"));
    // Off the end of one system comes the next.
    assert_eq!(step(&mut vm, Go::Over), place("drift", "query"));
}

#[test]
fn into_a_function_and_out_of_it() {
    let mut vm = debugger();
    run_to(&mut vm, "call");
    assert_eq!(step(&mut vm, Go::Into), place("twice", "twice-body"));
    let expected = [place("twice", "twice-body"), place("count", "call")];
    assert_eq!(stack(&vm), expected);
    assert_eq!(step(&mut vm, Go::Into), place("twice", "twice-result"));
    assert_eq!(step(&mut vm, Go::Out), place("count", "shadow"));
    assert_eq!(step(&mut vm, Go::Over), place("count", "hit"));
    assert_eq!(step(&mut vm, Go::Into), place("hit", "handler"));
    assert_eq!(step(&mut vm, Go::Out), place("count", "count-last"));
    // A function that only leads to an operation of the machine is still one.
    assert_eq!(step(&mut vm, Go::Into), place("say", "say-body"));
}

#[test]
fn over_a_wait_the_systems_run_meanwhile() {
    let mut vm = debugger();
    run_to(&mut vm, "wait");
    let began = show(&vm, "frames");
    assert_eq!(step(&mut vm, Go::Over), place("slow", "after-wait"));
    assert_eq!(show(&vm, "before"), began);
    let later = began.parse::<u32>().expect("a number") + 3;
    assert_eq!(show(&vm, "frames"), later.to_string());
}

#[test]
fn a_system_stopped_at_while_a_script_waits_shows_both() {
    let mut vm = debugger();
    run_to(&mut vm, "wait");
    vm.go(Go::Over);
    vm.break_on_system(0, true);
    assert_eq!(stop(&mut vm), Reason::System(0));
    let expected = [place("count", "count-first"), place("slow", "wait")];
    assert_eq!(stack(&vm), expected);
}

#[test]
fn only_lines_of_the_program_are_stepped_to() {
    let mut vm = debugger();
    let functions = [
        "start", "count", "twice", "hit", "say", "drift", "pick", "ask", "reap", "slow",
    ];
    let lines = PROGRAM.lines().count() as u32;
    for _ in 0..600 {
        let (name, at) = step(&mut vm, Go::Into);
        assert!(functions.contains(&name.as_str()), "{name}");
        assert!((1..=lines).contains(&at), "{name} {at}");
        for frame in vm.stack() {
            assert_eq!(frame.file, "src/main.rv");
        }
    }
}

/// A system of each kind, which `break_on_system` numbers in this order.
const CONDITIONS: &str = "\
let mut off: bool = false;
let mut n: u8 = 0;
fn ready() -> bool {
    n > 0
}
system never if off {                               //@never
    n += 100;
}
system once if n == 0 {
    n += 1;                                         //@once
}
system called if ready() {
    n += 1;                                         //@called
}
system matched if match n {
    0 => false,
    _ => true,
} {
    n += 1;                                         //@matched
}
system certain if true {
    n += 1;                                         //@certain
}
system always {
    n += 1;                                         //@always
}
";

fn stopping_at(system: usize) -> Debugger {
    let mut vm = debugger_of(CONDITIONS);
    vm.break_on_system(system, true);
    vm
}

fn runs_on(vm: &mut Debugger) {
    for frame in 0..5 {
        assert_eq!(vm.run([Pad(0); 2]), Outcome::Frame, "frame {frame}");
    }
}

#[test]
fn a_system_stops_where_its_body_begins() {
    let names = ["once", "called", "matched", "certain", "always"];
    for (system, name) in (1..).zip(names) {
        let mut vm = stopping_at(system);
        assert_eq!(stop_after(&mut vm), (Reason::System(system), 1), "{name}");
        let at = (name.to_owned(), line_in(CONDITIONS, name));
        assert_eq!(here(&vm), at);
    }
}

#[test]
fn a_system_that_does_not_run_does_not_stop() {
    runs_on(&mut stopping_at(0));
    // Its condition held in the first frame only, and the systems after it run
    // in the same frames.
    let mut vm = stopping_at(1);
    assert_eq!(stop(&mut vm), Reason::System(1));
    runs_on(&mut vm);
}

#[test]
fn a_breakpoint_on_a_condition_still_stops() {
    let mut vm = debugger_of(CONDITIONS);
    let never = line_in(CONDITIONS, "never");
    vm.set_breakpoints(&[breakpoint(never)]);
    assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
    assert_eq!(here(&vm), ("never".to_owned(), never));
}
