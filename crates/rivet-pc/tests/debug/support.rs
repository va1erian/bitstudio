//! Programs with lines and names, and short ways to drive a debugger.

use rivet_machine::Pad;
use rivet_mir::debug::{DebugInfo, FuncDebug, FuncKind, Kind, LocalInfo, LocalKind, SystemInfo};
use rivet_mir::{BinOp, FuncId, LocalId, Program, SourceLine, Stmt, Ty};
use rivet_pc::debug::{Breakpoint, Condition, Debugger, Go, Outcome, Reason, build_debug};

pub use crate::common::*;

pub fn at(line: u32) -> SourceLine {
    SourceLine { file: 0, line }
}

pub fn line(line: u32) -> Stmt {
    Stmt::Line(at(line))
}

pub fn call(func: u16, args: Vec<rivet_mir::Expr>) -> Stmt {
    Stmt::Call(None, FuncId(func), args)
}

pub fn add_global(id: u16, amount: i32) -> Stmt {
    let value = bin(BinOp::Add, Ty::I32, global(id), int(amount));
    Stmt::SetGlobal(rivet_mir::GlobalId(id), value)
}

pub fn named(name: &str, kind: FuncKind, line: u32, locals: Vec<LocalInfo>) -> Option<FuncDebug> {
    Some(FuncDebug {
        name: name.into(),
        kind,
        at: at(line),
        locals,
    })
}

pub fn value(name: &str, id: u16, kind: Kind, lines: (u32, u32)) -> LocalInfo {
    LocalInfo {
        name: name.into(),
        kind: LocalKind::Value(LocalId(id), kind),
        begins: true,
        lines,
    }
}

pub fn system(func: u16) -> SystemInfo {
    SystemInfo {
        func: FuncId(func),
        conditional: false,
        queries: Vec::new(),
    }
}

/// Two systems, `count` (which calls `double`) and `tally`, run each frame by
/// a `main` of the library.
///
/// ```text
/// 10 system count {
/// 11     g += 1;
/// 12     let r = double(g);
/// 13     log(r);
/// 14 }
/// 20 system tally {
/// 21     total += 1;
/// 22     log(total);
/// 23 }
/// 30 fn double(x) {
/// 31     let y = x + x;
/// 32     return y;
/// 33 }
/// ```
pub fn game() -> (Program, DebugInfo) {
    let main = vec![forever(vec![
        line(999),
        call(1, Vec::new()),
        call(2, Vec::new()),
        end_frame(),
    ])];
    let count = vec![
        line(11),
        add_global(0, 1),
        line(12),
        Stmt::Call(Some(LocalId(0)), FuncId(3), vec![global(0)]),
        line(13),
        log(local(0)),
    ];
    let tally = vec![line(21), add_global(1, 1), line(22), log(global(1))];
    let double = vec![
        line(31),
        set(1, bin(BinOp::Add, Ty::I32, local(0), local(0))),
        line(32),
        Stmt::Return(Some(local(1))),
    ];
    let mut program = program(vec![
        func("main", 0, &[], None, main),
        func("count", 0, &[Ty::I32], None, count),
        func("tally", 0, &[], None, tally),
        func("double", 1, &[Ty::I32, Ty::I32], Some(Ty::I32), double),
    ]);
    program.globals = vec![scalar("g", Ty::I32, 0), scalar("total", Ty::I32, 0)];
    let global_info = |name: &str, id| rivet_mir::debug::GlobalInfo {
        name: name.into(),
        global: rivet_mir::GlobalId(id),
        kind: Kind::Int,
    };
    let info = DebugInfo {
        globals: vec![global_info("g", 0), global_info("total", 1)],
        funcs: vec![
            None,
            named(
                "count",
                FuncKind::System,
                10,
                vec![value("r", 0, Kind::Int, (13, 14))],
            ),
            named("tally", FuncKind::System, 20, Vec::new()),
            named(
                "double",
                FuncKind::Function,
                30,
                vec![
                    value("x", 0, Kind::Int, (30, 33)),
                    value("y", 1, Kind::Int, (32, 33)),
                ],
            ),
        ],
        systems: vec![system(1), system(2)],
        ..DebugInfo::default()
    };
    (program, info)
}

pub fn debugger((program, info): (Program, DebugInfo)) -> Debugger {
    Debugger::new(build_debug(&program, info).expect("the program builds"))
}

pub fn breakpoint(line: u32) -> Breakpoint {
    Breakpoint {
        file: "file.rv".into(),
        line,
        condition: None,
    }
}

pub fn when(line: u32, condition: &str) -> Breakpoint {
    Breakpoint {
        condition: Some(Condition::parse(condition).expect("a condition")),
        ..breakpoint(line)
    }
}

pub fn run(debugger: &mut Debugger) -> Outcome {
    debugger.run([Pad::default(); 2])
}

/// Runs on over ends of frames until something stops the program.
pub fn stop(debugger: &mut Debugger) -> Reason {
    for _ in 0..100 {
        if let Outcome::Stopped(reason) = run(debugger) {
            return reason;
        }
    }
    panic!("nothing stops the program");
}

/// The lines of the stack, innermost first.
pub fn lines(debugger: &Debugger) -> Vec<u32> {
    debugger.stack().iter().map(|frame| frame.line).collect()
}

/// Steps and returns the stack's lines there.
pub fn step_to(debugger: &mut Debugger, go: Go) -> Vec<u32> {
    debugger.go(go);
    assert_eq!(stop(debugger), Reason::Step);
    lines(debugger)
}

/// The value of a path in the innermost frame, or the message against it.
pub fn show(debugger: &Debugger, path: &str) -> String {
    let path = rivet_pc::debug::Path::parse(path).expect("a path");
    match debugger.evaluate(&path, 0) {
        Ok(variable) => variable.value,
        Err(message) => message,
    }
}
