//! Breakpoints and the other reasons to stop.

use crate::support::*;
use rivet_pc::debug::{Path, Reason, Watch};

#[test]
fn breakpoints_are_hit_wherever_they_are_put() {
    // Each mark, the function and the mark it is placed on, and the frames
    // that end before it is met; the first system runs after one.
    let cases = [
        ("second-spawn", "start", "second-spawn", 0),
        ("start-header", "start", "start-header+1", 0),
        ("count-first", "count", "count-first", 1),
        ("count-header", "count", "count-first", 1),
        ("blank-in-count", "count", "shadow", 1),
        ("handler", "hit", "handler", 1),
        ("twice-header", "twice", "twice-body", 1),
        ("say-body", "say", "say-body", 1),
        ("query-body", "drift", "query-body", 1),
        ("arm-idle", "pick", "arm-idle", 1),
        ("arm-busy", "pick", "arm-busy", 4),
        ("else-if", "pick", "else-if", 2),
        ("else-body", "pick", "else-body", 3),
        ("despawn", "reap", "despawn", 4),
        ("after-wait", "slow", "after-wait", 5),
    ];
    for (wanted, function, placed, frames) in cases {
        let placed = match placed.strip_suffix("+1") {
            Some(mark) => line(mark) + 1,
            None => line(placed),
        };
        let mut vm = debugger();
        let lines = vm.set_breakpoints(&[breakpoint(line(wanted))]);
        assert_eq!(lines, [Some(placed)], "{wanted}");
        assert_eq!(
            stop_after(&mut vm),
            (Reason::Breakpoint(0), frames),
            "{wanted}"
        );
        assert_eq!(here(&vm), (function.to_owned(), placed), "{wanted}");
    }
}

#[test]
fn a_line_between_functions_belongs_to_the_one_above() {
    let mut vm = debugger();
    let lines = vm.set_breakpoints(&[breakpoint(line("blank-before-twice"))]);
    assert_eq!(lines, [None]);
}

#[test]
fn a_breakpoint_in_a_loop_stops_each_time_round() {
    let mut vm = debugger();
    vm.set_breakpoints(&[breakpoint(line("query-body"))]);
    for hits in 0..4 {
        assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
        assert_eq!(show(&vm, "ball.hits"), hits.to_string());
    }
}

#[test]
fn conditions_on_a_field_and_an_enum() {
    let mut vm = debugger();
    vm.set_breakpoints(&[when(line("query-body"), "ball.hits == 2")]);
    assert_eq!(stop_after(&mut vm), (Reason::Breakpoint(0), 3));
    assert_eq!(show(&vm, "ball.hits"), "2");
    let mut vm = debugger();
    vm.set_breakpoints(&[when(line("count-first"), "mode == Mode::Busy")]);
    assert_eq!(stop_after(&mut vm), (Reason::Breakpoint(0), 4));
    assert_eq!(show(&vm, "mode"), "Mode::Busy");
}

#[test]
fn a_watch_stops_when_its_value_changes() {
    let mut vm = debugger();
    let watch = |path: &str| Watch {
        path: Path::parse(path).expect("a path"),
        stop: true,
    };
    vm.set_watches(&[watch("mode"), watch("cells")]);
    let changed = |watch, from: &str, to: &str| Reason::Changed {
        watch,
        from: from.into(),
        to: to.into(),
    };
    assert_eq!(stop(&mut vm), changed(1, "[0] = 1", "[0] = 9"));
    // At the first statement after the change: the condition of the next system.
    assert_eq!(here(&vm), place("ask", "ask-header"));
    assert_eq!(stop(&mut vm), changed(0, "Mode::Idle", "Mode::Busy"));
}

#[test]
fn an_index_out_of_range_stops_with_the_locals_to_see() {
    let source = "let mut cells: [u8; 4] = [0; 4];
system s {
    let mut i: u16 = 2;
    i += 5;
    cells[i] = 1;            //@bad
}
";
    let mut vm = debugger_of(source);
    let Reason::Failed(error) = stop(&mut vm) else {
        panic!("it must fail");
    };
    let at = line_in(source, "bad");
    let start = format!("src/main.rv:{at}: index 7 is out of range");
    assert!(error.0.starts_with(&start), "{error}");
    assert_eq!(here(&vm), ("s".to_owned(), at));
    assert_eq!(show(&vm, "i"), "7");
    assert_eq!(show(&vm, "cells[3]"), "0");
}
