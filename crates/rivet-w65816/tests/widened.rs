//! Products of values widened from words, which take a shorter multiplication:
//! every combination of types and edge values against the interpreter.

mod common;

#[path = "common/program.rs"]
mod program;

use common::{Bus, init_globals, read_global, run};
use program::{bin, c, cast, global};
use rivet_mir::interp::{Interp, NoHal};
use rivet_mir::{BinOp, Expr, FuncId, GlobalId, Stmt, Ty};

const NARROW: [Ty; 3] = [Ty::U8, Ty::U16, Ty::I16];
const VALUES: [i32; 8] = [0, 1, 0x7F, 0xFF, 0x7FFF, 0x8000, 0xFFFF, 0x1234];
const CONSTANTS: [i32; 8] = [-32768, -1, 3, 255, 256, 32767, 32768, 65535];

fn check(globals: Vec<rivet_mir::Global>, exprs: Vec<Expr>, context: &str) {
    let mut globals = globals;
    let mut body = Vec::new();
    for (i, expr) in exprs.into_iter().enumerate() {
        body.push(Stmt::SetGlobal(GlobalId(globals.len() as u16), expr));
        globals.push(program::scalar(&format!("r{i}"), Ty::I32, 0));
    }
    body.push(Stmt::Return(None));
    let test = program::func("test", 0, vec![], None, body);
    let main = program::entry(vec![], vec![Stmt::Call(None, FuncId(0), vec![])]);
    let program = program::program(globals, vec![], vec![test, main]);
    let rom = rivet_w65816::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let mut bus = Bus::new(&rom.bytes);
    init_globals(&program, &rom, &mut bus);
    let mut interp = Interp::new(&program, NoHal);
    interp.call(FuncId(0), &[]).expect("not stopped");
    run(&rom, &program, &mut bus);
    for (i, wanted) in program.globals.iter().enumerate() {
        let found = read_global(&program, &rom, &bus, GlobalId(i as u16), 0);
        assert_eq!(found, interp.globals[i][0], "{context}: {}", wanted.name);
    }
}

/// A value of type `ty` with the low bits of `raw`.
fn of(ty: Ty, raw: i32) -> i32 {
    match ty {
        Ty::U8 => raw as u8 as i32,
        Ty::U16 => raw as u16 as i32,
        Ty::I16 => raw as i16 as i32,
        Ty::I32 => raw,
    }
}

#[test]
fn widened_products_match_the_interpreter() {
    for left in NARROW {
        for right in NARROW {
            for (round, &raw) in VALUES.iter().enumerate() {
                let other = VALUES[(round * 3 + 5) % VALUES.len()];
                let (a, b) = (of(left, raw), of(right, other));
                let globals = vec![
                    program::scalar("a", left, a),
                    program::scalar("b", right, b),
                    program::array("v", right, 4, vec![b; 4]),
                    program::scalar("i", Ty::U16, 2),
                ];
                let x = || cast(Ty::I32, global(0));
                let y = || cast(Ty::I32, global(1));
                let indexed = cast(Ty::I32, program::elem(2, global(3)));
                let mul = |a, b| bin(BinOp::Mul, Ty::I32, a, b);
                let mut exprs = vec![mul(x(), y()), mul(y(), x()), mul(x(), indexed)];
                for value in CONSTANTS {
                    exprs.push(mul(x(), c(value, Ty::I32)));
                    exprs.push(mul(c(value, Ty::I32), x()));
                }
                check(globals, exprs, &format!("{left:?} {a} * {right:?} {b}"));
            }
        }
    }
}
