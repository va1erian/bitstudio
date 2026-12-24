#[path = "../../../rivet-m68k/tests/common/generate.rs"]
mod generate;

use rivet_mir::Program;
use rivet_mir::interp::{Interp, NoHal};

use super::*;

fn globals(program: &Program) -> Vec<Vec<i32>> {
    let mut interp = Interp::new(program, NoHal);
    interp.call(program.entry, &[]);
    interp.globals
}

/// Sends every other value on its way to a local through another local, which
/// all of its type share.
fn detour(func: &mut Func) {
    let own = func.locals.len() as u16;
    let types = func.locals.clone();
    func.locals.extend(types);
    let through = |id: LocalId| {
        let ty = func.locals[id.index()];
        let first = func.locals.iter().position(|&t| t == ty);
        LocalId(own + first.unwrap_or(0) as u16)
    };
    insert(&mut func.body, &through, &mut 0);
}

fn insert(body: &mut Vec<Stmt>, through: &impl Fn(LocalId) -> LocalId, count: &mut u32) {
    for stmt in std::mem::take(body) {
        match stmt {
            Stmt::SetLocal(id, value) => {
                *count += 1;
                if count.is_multiple_of(2) {
                    body.push(Stmt::SetLocal(id, value));
                } else {
                    body.push(Stmt::SetLocal(through(id), value));
                    body.push(Stmt::SetLocal(id, Expr::Local(through(id))));
                }
            }
            Stmt::If(cond, mut then, mut other) => {
                insert(&mut then, through, count);
                insert(&mut other, through, count);
                body.push(Stmt::If(cond, then, other));
            }
            Stmt::Loop {
                cond,
                body: mut inner,
                mut step,
            } => {
                insert(&mut inner, through, count);
                insert(&mut step, through, count);
                body.push(Stmt::Loop {
                    cond,
                    body: inner,
                    step,
                });
            }
            other => body.push(other),
        }
    }
}

fn copies(program: &Program) -> usize {
    let mut found = Vec::new();
    for func in &program.funcs {
        find(&func.body, &mut found);
    }
    found.len()
}

/// Random programs do the same after merging, and most copies are gone.
#[test]
fn merging_changes_no_result() {
    let (mut before, mut after) = (0, 0);
    for seed in 0..1500 {
        let mut program = generate::program(seed);
        let expected = globals(&program);
        program.funcs.iter_mut().for_each(detour);
        before += copies(&program);
        let text = program.to_string();
        program.funcs.iter_mut().for_each(merge);
        after += copies(&program);
        assert_eq!(
            globals(&program),
            expected,
            "seed {seed}\n{text}\n{program}"
        );
    }
    assert!(after * 4 < before, "{after} of {before} copies are left");
}
