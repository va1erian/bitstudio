//! Puts what a function comes down to in place of the calls of it.
//!
//! The prelude wraps every operation in a function, such as `front.put`, and
//! games have many that only give a value, such as `solid(kind)`. For those the
//! call would cost more than what it does on a console.

use rivet_mir::{Expr, Func, HalOp, LocalId, Program, Stmt};

use crate::fold;
use crate::forward::{self, Arrays};

/// The weight ([`fold::weight`]) of a function that takes no more room than a call of it.
const LIGHT: usize = 8;

/// The weight of all copies of a function that is heavier. With more calls than
/// that, the room is worth more than the time.
const MOST_COPIED: usize = 600;

/// What a function comes down to, with its parameters as locals.
enum Core {
    Operation(HalOp, Vec<Expr>),
    /// An expression, and how often it reads each parameter.
    Value(Expr, Vec<usize>),
}

/// Replaces the calls of functions that are only a hardware operation.
pub fn operations(program: &mut Program) {
    let arrays = Arrays {
        globals: &program.globals,
        tables: &program.tables,
    };
    let found: Vec<_> = program.funcs.iter().map(operation).collect();
    for func in &mut program.funcs {
        replace(&mut func.body, &found, arrays);
    }
}

/// Replaces the calls of functions that are only an expression too, and settles
/// what that leaves behind. A debugger could not stop in such a function.
pub fn values(program: &mut Program) {
    let arrays = Arrays {
        globals: &program.globals,
        tables: &program.tables,
    };
    loop {
        let mut calls = vec![0; program.funcs.len()];
        for func in &program.funcs {
            count_calls(&func.body, &mut calls);
        }
        let cores = program.funcs.iter().zip(&calls);
        let found: Vec<_> = cores.map(|(func, &calls)| core(func, calls)).collect();
        let mut again = false;
        for func in &mut program.funcs {
            // A function may be an expression now that it calls nothing.
            if replace(&mut func.body, &found, arrays) {
                again = true;
            }
            forward::values(func, arrays);
        }
        if !again {
            return;
        }
    }
}

/// What the `calls` calls of a function are replaced by, if that has the room.
fn core(func: &Func, calls: usize) -> Option<Core> {
    let core = value(func).or_else(|| operation(func))?;
    let weight = match &core {
        Core::Operation(_, args) => args.iter().map(fold::weight).sum(),
        Core::Value(value, _) => fold::weight(value),
    };
    (weight <= LIGHT || weight * calls <= MOST_COPIED).then_some(core)
}

fn count_calls(body: &[Stmt], calls: &mut [usize]) {
    for stmt in body {
        match stmt {
            Stmt::Call(_, id, _) => calls[id.index()] += 1,
            Stmt::If(_, a, b)
            | Stmt::Loop {
                body: a, step: b, ..
            } => {
                count_calls(a, calls);
                count_calls(b, calls);
            }
            _ => {}
        }
    }
}

/// The statements of a function without the lines they are in.
fn statements(func: &Func) -> impl Iterator<Item = &Stmt> {
    func.body.iter().filter(|s| !matches!(s, Stmt::Line(_)))
}

fn operation(func: &Func) -> Option<Core> {
    let mut body = statements(func);
    let (Some(Stmt::Hal(None, op, args)), None | Some(Stmt::Return(None)), None) =
        (body.next(), body.next(), body.next())
    else {
        return None;
    };
    // A parameter that is used twice would be computed twice.
    let mut uses = vec![0; func.locals.len()];
    args.iter()
        .for_each(|arg| fold::count_reads(arg, &mut uses));
    let once = uses.iter().all(|&n| n == 1) && uses.len() == usize::from(func.params);
    once.then(|| Core::Operation(*op, args.clone()))
}

fn value(func: &Func) -> Option<Core> {
    let mut body = statements(func);
    let (Some(Stmt::Return(Some(value))), None) = (body.next(), body.next()) else {
        return None;
    };
    let mut uses = vec![0; func.locals.len()];
    fold::count_reads(value, &mut uses);
    Some(Core::Value(value.clone(), uses))
}

/// Whether there was a call to replace.
fn replace(body: &mut [Stmt], found: &[Option<Core>], arrays: Arrays) -> bool {
    let mut any = false;
    for stmt in body {
        match stmt {
            Stmt::Call(to, id, args) => {
                if let Some(core) = &found[id.index()]
                    && let Some(instead) = in_place(core, *to, args, arrays)
                {
                    *stmt = instead;
                    any = true;
                }
            }
            Stmt::If(_, then, other) => {
                any |= replace(then, found, arrays);
                any |= replace(other, found, arrays);
            }
            Stmt::Loop { body, step, .. } => {
                any |= replace(body, found, arrays);
                any |= replace(step, found, arrays);
            }
            _ => {}
        }
    }
    any
}

/// What does the same as calling a function with `args`, if that can be.
fn in_place(core: &Core, to: Option<LocalId>, args: &[Expr], arrays: Arrays) -> Option<Stmt> {
    match (core, to) {
        (Core::Operation(op, own), None) => {
            let new: Vec<_> = own.iter().map(|arg| substitute(arg, args)).collect();
            // A parameter alone, or converted, gets hardly larger than what is given for it.
            let fits = |(own, new)| fold::nodes(own) <= 2 || fold::fits(new);
            let fits = own.iter().zip(&new).all(fits);
            (fits && new.iter().all(|arg| arrays.hold(arg))).then_some(Stmt::Hal(None, *op, new))
        }
        (Core::Value(value, uses), Some(to)) => {
            // What is computed would be computed again for each use.
            let ready = |arg: &Expr| matches!(arg, Expr::Const(..) | Expr::Local(_));
            let cheap = args.iter().zip(uses).all(|(a, &n)| n <= 1 || ready(a));
            let value = cheap.then(|| substitute(value, args))?;
            (fold::fits(&value) && arrays.hold(&value)).then_some(Stmt::SetLocal(to, value))
        }
        _ => None,
    }
}

/// `expr` with the parameters replaced by their values.
fn substitute(expr: &Expr, values: &[Expr]) -> Expr {
    fold::with_locals(expr, &|id| values[id.index()].clone())
}
