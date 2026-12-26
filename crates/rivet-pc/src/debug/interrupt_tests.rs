//! A run that is interrupted all the time, in the middle of frames.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_machine::Pad;
use rivet_mir::assets::Assets;
use rivet_mir::debug::{DebugInfo, FuncDebug, FuncKind, SystemInfo};
use rivet_mir::instruments::FmInstrument;
use rivet_mir::{
    BinOp, Expr, Func, FuncId, Global, GlobalId, HalOp, Program, SourceLine, Stmt, Target, Ty,
};

use super::{Debugger, Outcome, build_debug};

fn read() -> Expr {
    Expr::Global(GlobalId(0))
}

fn constant(value: i32, ty: Ty) -> Expr {
    Expr::Const(value, ty)
}

fn call(func: u16) -> Stmt {
    Stmt::Call(None, FuncId(func), Vec::new())
}

fn func(name: &str, body: Vec<Stmt>) -> Func {
    Func {
        name: name.into(),
        params: 0,
        locals: Vec::new(),
        ret: None,
        body,
    }
}

/// `add` counts `g` up by one.
fn add() -> Vec<Stmt> {
    let more = Expr::Binary(
        BinOp::Add,
        Ty::I32,
        Box::new(read()),
        Box::new(constant(1, Ty::I32)),
    );
    vec![Stmt::SetGlobal(GlobalId(0), more)]
}

/// Each frame, two systems count, and the count shows as the backdrop's
/// colour, as the pitch of a noise and as a line of the log.
fn program() -> Program {
    let value = || Expr::Cast(Ty::U16, Box::new(read()));
    let colour = Stmt::Hal(None, HalOp::SetColor, vec![constant(0, Ty::U8), value()]);
    let noise = vec![
        constant(0, Ty::U8),
        constant(0, Ty::U8),
        value(),
        constant(15, Ty::U8),
    ];
    let main = vec![Stmt::Loop {
        cond: None,
        body: vec![
            call(1),
            call(2),
            colour,
            Stmt::Hal(None, HalOp::Voice, noise),
            Stmt::Hal(None, HalOp::Log, vec![read()]),
            Stmt::Hal(None, HalOp::EndFrame, Vec::new()),
        ],
        step: Vec::new(),
    }];
    Program {
        target: Target::Pc,
        title: "Test".into(),
        files: vec!["file.rv".into()],
        globals: vec![Global {
            name: "g".into(),
            ty: Ty::I32,
            len: None,
            init: vec![0],
        }],
        tables: Vec::new(),
        funcs: vec![
            func("main", main),
            func("first", vec![call(3), call(3), call(3)]),
            func("second", vec![call(3)]),
            func("add", add()),
        ],
        entry: FuncId(0),
        at_blank: None,
        assets: Assets {
            instruments: vec![FmInstrument::Noise],
            ..Assets::default()
        },
    }
}

fn debugger() -> Debugger {
    let own = |name: &str, kind| {
        Some(FuncDebug {
            name: name.into(),
            kind,
            at: SourceLine { file: 0, line: 1 },
            locals: Vec::new(),
        })
    };
    let system = |func| SystemInfo {
        func: FuncId(func),
        conditional: false,
        queries: Vec::new(),
    };
    let info = DebugInfo {
        funcs: vec![
            None,
            own("first", FuncKind::System),
            own("second", FuncKind::System),
            own("add", FuncKind::Function),
        ],
        systems: vec![system(1), system(2)],
        ..DebugInfo::default()
    };
    Debugger::new(build_debug(&program(), info).expect("the program builds"))
}

/// All that one frame makes, and what it cost.
#[derive(Debug, PartialEq)]
struct Made {
    picture: Vec<u8>,
    log: Vec<String>,
    sound: Vec<[f32; 2]>,
    instructions: u32,
    systems: Vec<u64>,
}

fn made(vm: &mut Debugger) -> Made {
    let mut sound = Vec::new();
    vm.take_audio(&mut sound);
    Made {
        picture: vm.picture().to_vec(),
        log: vm.take_log(),
        sound,
        instructions: vm.instructions(),
        systems: vm.systems().iter().map(|s| s.instructions).collect(),
    }
}

#[test]
fn interrupts_in_the_middle_of_frames_change_nothing() {
    let mut plain = debugger();
    let whole: Vec<Made> = (0..20)
        .map(|_| {
            assert_eq!(plain.run([Pad(0); 2]), Outcome::Frame);
            made(&mut plain)
        })
        .collect();
    assert!(whole[19].sound.iter().any(|s| s[0] != 0.0));
    assert_ne!(whole[0].picture, whole[19].picture);
    // Before every `every`th instruction, the same one again included.
    for every in [2, 3, 7, 11] {
        let mut vm = debugger();
        let flag = Arc::new(AtomicBool::new(false));
        vm.interrupt_on(flag.clone());
        let mut count = 0;
        for (frame, expected) in whole.iter().enumerate() {
            let mut interrupts = 0;
            loop {
                let hook = || {
                    count += 1;
                    flag.store(count % every == 0, Ordering::Relaxed);
                };
                match vm.run_hooked([Pad(0); 2], hook) {
                    Outcome::Interrupted => interrupts += 1,
                    Outcome::Frame => break,
                    other => panic!("{other:?}"),
                }
            }
            assert!(interrupts > 1, "frame {frame}");
            assert_eq!(&made(&mut vm), expected, "every {every}, frame {frame}");
        }
    }
}
