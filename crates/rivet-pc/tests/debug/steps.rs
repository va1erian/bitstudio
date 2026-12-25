//! Stepping into, over and out of calls, over ends of frames, and pausing.

use rivet_mir::debug::{DebugInfo, FuncKind};
use rivet_mir::{CmpOp, Stmt, Ty};
use rivet_pc::debug::{Debugger, Go, Outcome, Reason};

use crate::support::*;

fn at_line_12() -> Debugger {
    let mut vm = debugger(game());
    vm.set_breakpoints(&[breakpoint(12)]);
    assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
    vm.set_breakpoints(&[]);
    vm
}

#[test]
fn into_goes_to_every_statement() {
    let mut vm = at_line_12();
    let mut seen = Vec::new();
    for _ in 0..7 {
        seen.push(step_to(&mut vm, Go::Into));
    }
    let wanted: [&[u32]; 7] = [&[31, 12], &[32, 12], &[13], &[21], &[22], &[11], &[12]];
    assert_eq!(seen, wanted);
}

#[test]
fn over_passes_calls_and_arrives_in_what_runs_next() {
    let mut vm = at_line_12();
    assert_eq!(step_to(&mut vm, Go::Over), [13]);
    // The last statement of a system: on in the next system.
    assert_eq!(step_to(&mut vm, Go::Over), [21]);
    assert_eq!(step_to(&mut vm, Go::Over), [22]);
    // And over the end of the frame.
    vm.go(Go::Over);
    assert_eq!(run(&mut vm), Outcome::Frame);
    assert_eq!(run(&mut vm), Outcome::Stopped(Reason::Step));
    assert_eq!(lines(&vm), [11]);
}

#[test]
fn out_returns_to_the_caller() {
    let mut vm = at_line_12();
    step_to(&mut vm, Go::Into);
    assert_eq!(step_to(&mut vm, Go::Out), [13]);
    assert_eq!(step_to(&mut vm, Go::Out), [21]);
}

#[test]
fn a_breakpoint_met_during_a_step_wins() {
    let mut vm = at_line_12();
    vm.set_breakpoints(&[breakpoint(32)]);
    vm.go(Go::Over);
    assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
    assert_eq!(lines(&vm), [32, 12]);
    // The step is over with it.
    vm.set_breakpoints(&[]);
    assert_eq!(run(&mut vm), Outcome::Frame);
    assert_eq!(run(&mut vm), Outcome::Frame);
}

#[test]
fn pause_stops_a_running_program_at_the_next_statement() {
    let mut vm = debugger(game());
    assert_eq!(run(&mut vm), Outcome::Frame);
    vm.go(Go::Pause);
    assert_eq!(run(&mut vm), Outcome::Stopped(Reason::Pause));
    assert_eq!(lines(&vm), [11]);
    assert_eq!(run(&mut vm), Outcome::Frame);
}

#[test]
fn systems_can_stop_when_they_start() {
    let mut vm = debugger(game());
    vm.break_on_system(1, true);
    vm.break_on_system(7, true);
    for _ in 0..2 {
        assert_eq!(stop(&mut vm), Reason::System(1));
        assert_eq!(lines(&vm), [21]);
    }
    assert!(vm.systems()[1].breaks);
    vm.break_on_system(1, false);
    assert_eq!(run(&mut vm), Outcome::Frame);
    assert_eq!(run(&mut vm), Outcome::Frame);
}

/// A script waits in the library, which runs the system meanwhile.
///
/// ```text
/// 1 fn talk() {
/// 2     wait(3);
/// 3     log(1);
/// 4 }
/// 6 system tick {
/// 7     n += 1;
/// 8 }
/// ```
fn script() -> Debugger {
    let turn = vec![call(3, Vec::new()), end_frame()];
    let wait = count(0, 3, vec![call(2, Vec::new())]).to_vec();
    let main = vec![call(1, Vec::new()), forever(turn.clone())];
    let talk = vec![line(2), call(4, Vec::new()), line(3), log(int(1))];
    let mut program = program(vec![
        func("main", 0, &[], None, main),
        func("talk", 0, &[], None, talk),
        func("turn", 0, &[], None, turn),
        func("tick", 0, &[], None, vec![line(7), add_global(0, 1)]),
        func("wait", 0, &[Ty::U16], None, wait),
    ]);
    program.globals = vec![scalar("n", Ty::I32, 0)];
    let info = DebugInfo {
        funcs: vec![
            None,
            named("talk", FuncKind::Function, 1, Vec::new()),
            None,
            named("tick", FuncKind::System, 6, Vec::new()),
            None,
        ],
        systems: vec![system(3)],
        ..DebugInfo::default()
    };
    debugger((program, info))
}

#[test]
fn over_a_wait_arrives_after_it() {
    let mut vm = script();
    vm.set_breakpoints(&[breakpoint(2)]);
    assert_eq!(stop(&mut vm), Reason::Breakpoint(0));
    vm.go(Go::Over);
    let mut frames = 0;
    while run(&mut vm) == Outcome::Frame {
        frames += 1;
        // Between frames the script that waits is the stack.
        assert_eq!(lines(&vm), [2]);
    }
    assert_eq!(frames, 3);
    assert_eq!(lines(&vm), [3]);
}

#[test]
fn into_a_wait_arrives_in_the_system_that_runs_meanwhile() {
    let mut vm = script();
    vm.go(Go::Into);
    assert_eq!(stop(&mut vm), Reason::Step);
    assert_eq!(step_to(&mut vm, Go::Into), [7, 2]);
}

#[test]
fn library_lines_are_no_statements() {
    let mut vm = debugger(game());
    assert_eq!(vm.set_breakpoints(&[breakpoint(999)]), [None]);
    vm.go(Go::Into);
    assert_eq!(stop(&mut vm), Reason::Step);
    assert_eq!(lines(&vm), [11]);
}

#[test]
fn a_line_without_code_is_no_statement() {
    // A line at the end of a block, and a statement that needs no instruction.
    let empty = Stmt::If(c(1, Ty::U8), vec![line(3)], Vec::new());
    let dead = Stmt::If(
        cmp(CmpOp::Eq, Ty::U8, c(0, Ty::U8), c(1, Ty::U8)),
        Vec::new(),
        Vec::new(),
    );
    let body = vec![
        line(2),
        empty,
        dead,
        line(4),
        set(0, local(0)),
        line(5),
        log(int(1)),
    ];
    let program = once(&[Ty::I32], body);
    let info = DebugInfo {
        funcs: vec![named("main", FuncKind::Function, 1, Vec::new())],
        ..DebugInfo::default()
    };
    let mut vm = debugger((program, info));
    let placed = vm.set_breakpoints(&[breakpoint(3), breakpoint(4)]);
    assert_eq!(placed, [Some(5), Some(5)]);
}
