//! Where breakpoints are, when they stop, and going on from them.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_mir::{CmpOp, Stmt, Ty};
use rivet_pc::debug::{Condition, Outcome, Reason};

use crate::support::*;

/// `f` has a loop with two statements on one line, then `a(); b();` on one.
///
/// ```text
/// 1  on start {
/// 3      for i in 0..3 { n += 1; n += 10; }
/// 4
/// 5      bump(); bump();
/// 6  }
/// 8  fn bump() {
/// 9      n += 100;
/// 10 }
/// ```
fn loops() -> rivet_pc::debug::Debugger {
    let body = vec![line(3), add_global(0, 1), line(3), add_global(0, 10)];
    let mut start = count(0, 3, body).to_vec();
    start.insert(0, line(3));
    start.extend([line(5), call(2, Vec::new()), line(5), call(2, Vec::new())]);
    let main = vec![call(1, Vec::new()), forever(vec![end_frame()])];
    let mut program = program(vec![
        func("main", 0, &[], None, main),
        func("start", 0, &[Ty::U16], None, start),
        func("bump", 0, &[], None, vec![line(9), add_global(0, 100)]),
    ]);
    program.globals = vec![scalar("n", Ty::I32, 0)];
    let info = rivet_mir::debug::DebugInfo {
        globals: vec![rivet_mir::debug::GlobalInfo {
            name: "n".into(),
            global: rivet_mir::GlobalId(0),
            kind: rivet_mir::debug::Kind::Int,
        }],
        funcs: vec![
            None,
            named("start", rivet_mir::debug::FuncKind::Handler, 1, Vec::new()),
            named("bump", rivet_mir::debug::FuncKind::Function, 8, Vec::new()),
        ],
        ..Default::default()
    };
    debugger((program, info))
}

/// The values of `n` at all stops until the first frame ends.
fn stops(debugger: &mut rivet_pc::debug::Debugger) -> Vec<String> {
    let mut seen = Vec::new();
    while let Outcome::Stopped(Reason::Breakpoint(_)) = run(debugger) {
        seen.push(show(debugger, "n"));
    }
    seen
}

#[test]
fn a_line_stops_once_each_time_it_is_reached() {
    let mut vm = loops();
    assert_eq!(vm.set_breakpoints(&[breakpoint(3)]), [Some(3)]);
    // Entering the loop, then each iteration: at the first statement of the
    // line reached, and not again at the second.
    assert_eq!(stops(&mut vm), ["0", "11", "22"]);
}

#[test]
fn calls_in_a_line_do_not_make_it_a_new_visit() {
    let mut vm = loops();
    vm.set_breakpoints(&[breakpoint(5), breakpoint(9)]);
    // Line 5 once, then `bump` for each of its two calls.
    assert_eq!(stops(&mut vm), ["33", "33", "133"]);
}

#[test]
fn a_breakpoint_moves_to_the_next_statement_of_its_function() {
    let mut vm = loops();
    let wanted = [
        breakpoint(1),
        breakpoint(2),
        breakpoint(4),
        breakpoint(6),
        breakpoint(8),
        breakpoint(10),
        breakpoint(999),
        rivet_pc::debug::Breakpoint {
            file: "other.rv".into(),
            ..breakpoint(3)
        },
    ];
    let placed = vm.set_breakpoints(&wanted);
    assert_eq!(
        placed,
        [Some(3), Some(3), Some(5), None, Some(9), None, None, None]
    );
}

#[test]
fn going_on_does_not_stop_at_the_same_place_again() {
    let mut vm = debugger(game());
    vm.set_breakpoints(&[breakpoint(11)]);
    for frame in 1..=3 {
        assert_eq!(run(&mut vm), Outcome::Stopped(Reason::Breakpoint(0)));
        assert_eq!(show(&vm, "g"), (frame - 1).to_string());
        assert_eq!(run(&mut vm), Outcome::Frame);
    }
}

#[test]
fn a_one_statement_loop_stops_in_every_iteration() {
    let cond = cmp(CmpOp::Lt, Ty::I32, global(0), int(3));
    let body = vec![line(2), add_global(0, 1)];
    let spin = Stmt::Loop {
        cond: Some(cond),
        body,
        step: Vec::new(),
    };
    let mut program = once(&[], vec![line(1), spin]);
    program.globals = vec![scalar("n", Ty::I32, 0)];
    let info = rivet_mir::debug::DebugInfo {
        funcs: vec![named(
            "main",
            rivet_mir::debug::FuncKind::Function,
            1,
            Vec::new(),
        )],
        ..Default::default()
    };
    let mut vm = debugger((program, info));
    vm.set_breakpoints(&[breakpoint(2)]);
    for _ in 0..3 {
        assert_eq!(run(&mut vm), Outcome::Stopped(Reason::Breakpoint(0)));
    }
    assert_eq!(run(&mut vm), Outcome::Frame);
}

#[test]
fn conditions_choose_when_to_stop() {
    let cases = [
        ("g == 2", 2),
        ("g >= 2", 2),
        ("g > 2", 3),
        ("g > 2.5", 3),
        ("g != 0", 1),
        ("g == total", 0),
        ("g < total", 0),
    ];
    for (condition, first) in cases {
        let mut vm = debugger(game());
        let condition = Condition::parse(condition).expect("a condition");
        let text = condition.to_string();
        let mut wanted = breakpoint(11);
        wanted.condition = Some(condition);
        vm.set_breakpoints(&[wanted]);
        let stopped = (0..5).any(|_| run(&mut vm) != Outcome::Frame);
        assert_eq!(stopped, text != "g < total", "{text}");
        if stopped {
            assert_eq!(show(&vm, "g"), first.to_string(), "{text}");
        }
    }
}

#[test]
fn a_condition_that_cannot_be_worked_out_stops_and_says_why() {
    let cases = [
        ("foo == 1", "there is no `foo` here"),
        ("g", "`g` is not true or false"),
        ("g == true", "`g` cannot be compared with this"),
        ("g == Mode::Play", "there is no `Mode::Play` for this"),
    ];
    for (condition, message) in cases {
        let mut vm = debugger(game());
        vm.set_breakpoints(&[when(11, condition)]);
        let reason = Reason::BadCondition {
            breakpoint: 0,
            error: message.into(),
        };
        assert_eq!(run(&mut vm), Outcome::Stopped(reason), "{condition}");
    }
}

#[test]
fn conditions_see_the_locals_of_the_line() {
    let mut vm = debugger(game());
    vm.set_breakpoints(&[when(32, "y == 6")]);
    assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
    assert_eq!(show(&vm, "x"), "3");
}

#[test]
fn an_interrupted_run_goes_on_as_if_nothing_was() {
    let mut vm = debugger(game());
    let flag = Arc::new(AtomicBool::new(false));
    vm.interrupt_on(flag.clone());
    vm.set_breakpoints(&[breakpoint(12)]);
    assert_eq!(run(&mut vm), Outcome::Stopped(Reason::Breakpoint(0)));
    flag.store(true, Ordering::Relaxed);
    for _ in 0..3 {
        assert_eq!(run(&mut vm), Outcome::Interrupted);
    }
    assert_eq!(lines(&vm), [12]);
    flag.store(false, Ordering::Relaxed);
    // The statement it stood at does not stop it a second time.
    assert_eq!(run(&mut vm), Outcome::Frame);
    assert_eq!(vm.take_log(), ["2", "1"]);
}
