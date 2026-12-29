//! Compiled code against the reference interpreter.

mod common;

#[path = "common/program.rs"]
mod program;

#[path = "common/gen.rs"]
mod r#gen;

use common::{Bus, init_globals, read_global, run};
use rivet_mir::interp::{Interp, NoHal};
use rivet_mir::{FuncId, GlobalId, Program, Ty};
use rivet_w65816::Chip;

/// The console's own processor, and what else a program can run on.
const CHIPS: [Option<Chip>; 2] = [None, Some(Chip::Sa1)];

/// Runs `program` both ways and reports the first difference.
fn check(program: &Program, test: FuncId, chip: Option<Chip>) -> Result<(), String> {
    let rom = rivet_w65816::build_with(program, chip).map_err(|e| e.to_string())?;
    let mut bus = Bus::with_chip(&rom.bytes, chip);
    init_globals(program, &rom, &mut bus);
    let mut interp = Interp::new(program, NoHal);
    let returned = interp.call(test, &[]).expect("not stopped");
    let result = program.globals.len() - 1;
    interp.globals[result][0] = returned;
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run(&rom, program, &mut bus)
    }));
    if panicked.is_err() {
        return Err(format!("crashed\n{}", rom.listing));
    }
    for (i, global) in program.globals.iter().enumerate() {
        for (j, expected) in interp.globals[i].iter().enumerate() {
            let found = read_global(program, &rom, &bus, GlobalId(i as u16), j);
            if found != *expected {
                return Err(format!("{}[{j}]: {found} != {expected}", global.name));
            }
        }
    }
    Ok(())
}

#[test]
fn random_programs_match_the_interpreter() {
    let count: u64 = std::env::var("RIVET_FUZZ")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1500);
    for seed in 0..count {
        let (program, test, _) = r#gen::random(seed);
        for chip in CHIPS {
            if let Err(why) = check(&program, test, chip) {
                panic!("seed {seed} on {chip:?}: {why}\n{program}");
            }
        }
    }
}

#[test]
fn every_operator_on_edge_values() {
    use rivet_mir::{BinOp, CmpOp, Expr, Stmt, UnOp};
    let mut rng = r#gen::Rng::new(7);
    for ty in [Ty::U8, Ty::U16, Ty::I16, Ty::I32] {
        for round in 0..60 {
            // Operands from globals so that nothing is folded.
            let (a, b) = (rng.value(ty), rng.value(ty));
            let shift = rng.below(ty.bytes() * 8) as i32;
            let mut ops = vec![
                BinOp::Add,
                BinOp::Sub,
                BinOp::Mul,
                BinOp::Div,
                BinOp::Rem,
                BinOp::And,
                BinOp::Or,
                BinOp::Xor,
                BinOp::Shl,
                BinOp::Shr,
            ];
            if ty == Ty::I32 {
                ops.extend([BinOp::FixMul, BinOp::FixDiv]);
            }
            let mut exprs: Vec<(Expr, Ty)> = Vec::new();
            let x = || program::global(0);
            let y = || program::global(1);
            for &op in &ops {
                if matches!(op, BinOp::Shl | BinOp::Shr) {
                    let by = program::c(shift, Ty::U16);
                    exprs.push((program::bin(op, ty, x(), by), ty));
                    let by = program::global(2);
                    exprs.push((program::bin(op, ty, x(), by), ty));
                } else {
                    exprs.push((program::bin(op, ty, x(), y()), ty));
                    let constant = program::c(b, ty);
                    exprs.push((program::bin(op, ty, x(), constant), ty));
                }
            }
            for op in [UnOp::Neg, UnOp::Not] {
                exprs.push((Expr::Unary(op, Box::new(x())), ty));
            }
            for op in [
                CmpOp::Eq,
                CmpOp::Ne,
                CmpOp::Lt,
                CmpOp::Le,
                CmpOp::Gt,
                CmpOp::Ge,
            ] {
                exprs.push((program::cmp(op, ty, x(), y()), Ty::U8));
                exprs.push((program::cmp(op, ty, x(), program::c(b, ty)), Ty::U8));
            }
            for to in [Ty::U8, Ty::U16, Ty::I16, Ty::I32] {
                exprs.push((program::cast(to, x()), to));
            }
            let mut globals = vec![
                program::scalar("x", ty, a),
                program::scalar("y", ty, b),
                program::scalar("shift", Ty::U16, shift),
            ];
            let mut body = Vec::new();
            for (i, (expr, out)) in exprs.into_iter().enumerate() {
                let id = GlobalId(globals.len() as u16);
                globals.push(program::scalar(&format!("r{i}"), out, 0));
                body.push(Stmt::SetGlobal(id, expr));
            }
            body.push(Stmt::Return(None));
            let test = program::func("test", 0, vec![], None, body);
            let main = program::entry(vec![], vec![Stmt::Call(None, FuncId(0), vec![])]);
            globals.push(program::scalar("result", ty, 0));
            let program = program::program(globals, vec![], vec![test, main]);
            for chip in CHIPS {
                if let Err(why) = check_void(&program, chip) {
                    panic!("{ty:?} round {round} a={a} b={b} shift={shift} on {chip:?}: {why}");
                }
            }
        }
    }
}

fn check_void(program: &Program, chip: Option<Chip>) -> Result<(), String> {
    let rom = rivet_w65816::build_with(program, chip).map_err(|e| e.to_string())?;
    let mut bus = Bus::with_chip(&rom.bytes, chip);
    init_globals(program, &rom, &mut bus);
    let mut interp = Interp::new(program, NoHal);
    interp.call(FuncId(0), &[]).expect("not stopped");
    run(&rom, program, &mut bus);
    for (i, global) in program.globals.iter().enumerate() {
        let found = read_global(program, &rom, &bus, GlobalId(i as u16), 0);
        let expected = interp.globals[i][0];
        if found != expected {
            return Err(format!("{}: {found} != {expected}", global.name));
        }
    }
    Ok(())
}
