//! Failing programs, reset, the budget, and running just like the machine.

use rivet_machine::{Machine, Pad};
use rivet_mir::debug::{DebugInfo, FuncKind, Kind};
use rivet_mir::instruments::{FmInstrument, FmPatch, Operator};
use rivet_mir::{BinOp, Expr, GlobalId, HalOp, Program, Stmt, Ty};
use rivet_pc::debug::{Go, Outcome, Reason, build_debug};
use rivet_pc::{PcMachine, build};

use crate::support::*;

fn one_function(
    program: Program,
    locals: Vec<rivet_mir::debug::LocalInfo>,
) -> (Program, DebugInfo) {
    let info = DebugInfo {
        funcs: vec![named("main", FuncKind::Function, 1, locals)],
        ..DebugInfo::default()
    };
    (program, info)
}

#[test]
fn a_failed_program_can_still_be_looked_at() {
    let store = Stmt::SetElem(GlobalId(0), local(0), c(1, Ty::U8));
    let body = vec![line(2), set(0, c(9, Ty::U16)), line(3), store];
    let mut program = once(&[Ty::U16], body);
    program.globals = vec![array("grid", Ty::U8, 8, &[])];
    let locals = vec![value("i", 0, Kind::Int, (2, 9))];
    let mut vm = debugger(one_function(program, locals));
    let failed = Outcome::Stopped(Reason::Failed(rivet_machine::MachineError(
        "file.rv:3: index 9 is out of range for `grid` (8 elements)".into(),
    )));
    assert_eq!(run(&mut vm), failed);
    assert_eq!(lines(&vm), [3]);
    assert_eq!(show(&vm, "i"), "9");
    vm.go(Go::Into);
    assert_eq!(run(&mut vm), failed);
    vm.reset();
    assert!(vm.stack().is_empty());
    assert_eq!(run(&mut vm), failed);
}

#[test]
fn the_budget_covers_a_frame_across_stops() {
    let spin = forever(vec![line(3), log(int(1))]);
    let program = once(&[], vec![line(2), spin]);
    let mut machine = PcMachine::new(build(&program).expect("builds"));
    machine.set_budget(100);
    let error = machine.step([Pad::default(); 2]).expect_err("stuck");
    let mut vm = debugger(one_function(program, Vec::new()));
    vm.set_budget(100);
    vm.set_breakpoints(&[breakpoint(3)]);
    let mut stops = 0;
    let reason = loop {
        match stop(&mut vm) {
            Reason::Breakpoint(0) => stops += 1,
            reason => break reason,
        }
    };
    assert!(stops > 5);
    assert_eq!(reason, Reason::Failed(error));
    assert_eq!(vm.instructions(), machine.instructions());
}

#[test]
fn a_new_budget_waits_for_the_next_frame() {
    let mut vm = debugger(game());
    vm.set_breakpoints(&[breakpoint(13)]);
    stop(&mut vm);
    vm.set_budget(10);
    vm.set_breakpoints(&[]);
    assert_eq!(run(&mut vm), Outcome::Frame);
    assert!(vm.instructions() > 10);
    assert!(matches!(stop(&mut vm), Reason::Failed(_)));
    assert_eq!(vm.instructions(), 10);
}

/// A game that changes its picture, sounds and logs in every frame.
fn noisy() -> (Program, DebugInfo) {
    let (mut program, info) = game();
    let operator = Operator {
        attack: 31,
        decay: 0,
        sustain: 0,
        fade: 0,
        release: 9,
        level: 0,
        multiple: 1,
        detune: 0,
        scaling: 0,
    };
    program.assets.instruments = vec![FmInstrument::Patch(FmPatch {
        algorithm: 7,
        feedback: 0,
        operators: [operator; 4],
    })];
    let pitch = bin(
        BinOp::Mul,
        Ty::U16,
        cast(Ty::U16, global(0)),
        c(64, Ty::U16),
    );
    let args = vec![c(0, Ty::U8), c(0, Ty::U8), pitch, c(12, Ty::U8)];
    program.funcs[2].body.extend([
        line(23),
        Stmt::Hal(None, HalOp::Voice, args),
        Stmt::Hal(
            None,
            HalOp::SetColor,
            vec![c(0, Ty::U8), Expr::Cast(Ty::U16, Box::new(global(0)))],
        ),
    ]);
    (program, info)
}

#[test]
fn stopping_changes_nothing_the_program_makes() {
    let (program, info) = noisy();
    let mut machine = PcMachine::new(build(&program).expect("builds"));
    let image = build_debug(&program, info).expect("builds");
    assert_eq!(image.image(), &build(&program).expect("builds"));
    assert_eq!(image.info().systems.len(), 2);
    let mut vm = rivet_pc::debug::Debugger::new(image);
    assert_eq!(vm.size(), machine.size());
    for frame in 0..8 {
        machine.step([Pad(frame); 2]).expect("runs");
        vm.go(Go::Into);
        let mut stops = 0;
        while vm.run([Pad(frame); 2]) != Outcome::Frame {
            stops += 1;
            vm.go(Go::Into);
        }
        assert!(stops >= 8, "{stops}");
        assert_eq!(vm.picture(), machine.picture());
        assert_eq!(vm.take_log(), machine.take_log());
        assert_eq!(vm.instructions(), machine.instructions());
        let (mut ours, mut theirs) = (Vec::new(), Vec::new());
        vm.take_audio(&mut ours);
        machine.take_audio(&mut theirs);
        assert_eq!(ours, theirs);
        assert!(ours.iter().any(|sample| sample[0] != 0.0));
    }
}

#[test]
fn reset_starts_the_program_over() {
    let mut vm = debugger(game());
    vm.set_breakpoints(&[breakpoint(13)]);
    stop(&mut vm);
    vm.reset();
    assert!(vm.stack().is_empty());
    assert_eq!(show(&vm, "g"), "0");
    stop(&mut vm);
    assert_eq!(show(&vm, "g"), "1");
    assert_eq!(lines(&vm), [13]);
}

#[test]
fn info_that_does_not_fit_the_program_is_refused() {
    let refused = |change: fn(&mut DebugInfo)| {
        let (program, mut info) = game();
        change(&mut info);
        assert!(build_debug(&program, info).is_err());
    };
    refused(|info| info.funcs.truncate(2));
    refused(|info| info.globals[0].global = GlobalId(7));
    refused(|info| info.globals[0].kind = Kind::Enum(0));
    refused(|info| info.systems[0].func = rivet_mir::FuncId(9));
    refused(|info| info.systems[0].func = rivet_mir::FuncId(0));
    refused(|info| {
        info.funcs[1] = named(
            "f",
            FuncKind::System,
            1,
            vec![value("a", 5, Kind::Int, (1, 2))],
        )
    });
    refused(|info| {
        info.entities = Some(rivet_mir::debug::EntityStore {
            mask: GlobalId(0),
            more: None,
        });
    });
    refused(|info| {
        info.components = vec![rivet_mir::debug::ComponentInfo {
            name: "C".into(),
            bit: 32,
            fields: Vec::new(),
        }];
    });
    refused(|info| {
        if let Some(func) = &mut info.funcs[1] {
            func.at.file = 3;
        }
    });
}

#[test]
fn everything_can_go_to_another_thread() {
    use rivet_pc::debug as d;
    fn data<T: Clone + Send + PartialEq + std::fmt::Debug>() {}
    fn send<T: Send>() {}
    send::<d::Debugger>();
    data::<d::Frame>();
    data::<d::Variable>();
    data::<d::Entity>();
    data::<d::System>();
    data::<d::Reason>();
    data::<d::Breakpoint>();
    data::<d::Watch>();
}
