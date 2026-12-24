//! Measures the virtual machine's instruction rate:
//! `cargo run --release -p rivet-pc --example speed`.

use std::time::Instant;

use rivet_machine::{Machine, Pad};
use rivet_mir::assets::Assets;
use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, Global, GlobalId, HalOp, LocalId, Program, Stmt, Target, Ty,
};
use rivet_pc::{PcMachine, build};

/// Iterations of the inner loop per frame.
const WORK: i32 = 5_000_000;

fn local(id: u16) -> Expr {
    Expr::Local(LocalId(id))
}

fn bin(op: BinOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, ty, Box::new(a), Box::new(b))
}

/// Each frame: a counted loop mixing additions, logic, shifts and array
/// accesses over `I32` and `U16` values.
fn workload() -> Program {
    let c = Expr::Const;
    let index = bin(
        BinOp::And,
        Ty::U16,
        Expr::Cast(Ty::U16, Box::new(local(0))),
        c(255, Ty::U16),
    );
    let element = Expr::Elem(GlobalId(0), Box::new(index.clone()));
    let body = vec![
        Stmt::SetLocal(LocalId(1), bin(BinOp::Add, Ty::I32, local(1), local(0))),
        Stmt::SetLocal(
            LocalId(2),
            bin(
                BinOp::Xor,
                Ty::I32,
                local(2),
                bin(BinOp::Shl, Ty::I32, local(1), c(3, Ty::U16)),
            ),
        ),
        Stmt::SetElem(
            GlobalId(0),
            index,
            bin(BinOp::Add, Ty::I32, element, local(2)),
        ),
    ];
    let next = bin(BinOp::Add, Ty::I32, local(0), c(1, Ty::I32));
    let frame = vec![
        Stmt::SetLocal(LocalId(0), c(0, Ty::I32)),
        Stmt::Loop {
            cond: Some(Expr::Compare(
                CmpOp::Lt,
                Ty::I32,
                Box::new(local(0)),
                Box::new(c(WORK, Ty::I32)),
            )),
            body,
            step: vec![Stmt::SetLocal(LocalId(0), next)],
        },
        Stmt::Hal(None, HalOp::EndFrame, Vec::new()),
    ];
    Program {
        target: Target::Pc,
        title: "Speed".into(),
        files: Vec::new(),
        globals: vec![Global {
            name: "data".into(),
            ty: Ty::I32,
            len: Some(256),
            init: Vec::new(),
        }],
        tables: Vec::new(),
        funcs: vec![Func {
            name: "main".into(),
            params: 0,
            locals: vec![Ty::I32; 3],
            ret: None,
            body: vec![Stmt::Loop {
                cond: None,
                body: frame,
                step: Vec::new(),
            }],
        }],
        entry: FuncId(0),
        at_blank: None,
        assets: Assets::default(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut machine = PcMachine::new(build(&workload())?);
    machine.set_budget(u32::MAX);
    for _ in 0..3 {
        let start = Instant::now();
        let mut instructions = 0u64;
        for _ in 0..10 {
            machine.step([Pad::default(); 2])?;
            instructions += u64::from(machine.instructions());
        }
        let seconds = start.elapsed().as_secs_f64();
        println!(
            "{instructions} instructions in {seconds:.3} s: {:.0} million/s",
            instructions as f64 / seconds / 1e6
        );
    }
    Ok(())
}
