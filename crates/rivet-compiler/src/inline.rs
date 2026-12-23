//! Puts the hardware operation in place of a call that only leads to it.
//!
//! The prelude wraps every operation in a function, such as `front.put`. For
//! those the call would cost more than what it does on a console.

use rivet_mir::{Expr, Func, HalOp, LocalId, Program, Stmt};

use crate::fold;

/// A function that does one hardware operation with its parameters.
struct Forwarder {
    op: HalOp,
    args: Vec<Expr>,
}

/// Replaces the calls of functions that are only a hardware operation.
pub fn forwarders(program: &mut Program) {
    let found: Vec<Option<Forwarder>> = program.funcs.iter().map(forwarder).collect();
    for func in &mut program.funcs {
        replace(&mut func.body, &found);
    }
}

fn forwarder(func: &Func) -> Option<Forwarder> {
    let mut body = func.body.iter().filter(|s| !matches!(s, Stmt::Line(_)));
    let (Some(Stmt::Hal(None, op, args)), None | Some(Stmt::Return(None)), None) =
        (body.next(), body.next(), body.next())
    else {
        return None;
    };
    // A parameter that is used twice would be computed twice.
    let mut uses = vec![0; func.locals.len()];
    for arg in args {
        fold::any(arg, &mut |e| {
            if let Expr::Local(id) = e {
                uses[id.index()] += 1;
            }
            false
        });
    }
    let once = uses.iter().all(|&n| n == 1) && uses.len() == usize::from(func.params);
    once.then(|| Forwarder {
        op: *op,
        args: args.clone(),
    })
}

fn replace(body: &mut [Stmt], found: &[Option<Forwarder>]) {
    for stmt in body {
        match stmt {
            Stmt::Call(None, id, values) => {
                if let Some(Forwarder { op, args }) = &found[id.index()] {
                    let args = args.iter().map(|arg| substitute(arg, values)).collect();
                    *stmt = Stmt::Hal(None, *op, args);
                }
            }
            Stmt::If(_, then, other) => {
                replace(then, found);
                replace(other, found);
            }
            Stmt::Loop { body, step, .. } => {
                replace(body, found);
                replace(step, found);
            }
            _ => {}
        }
    }
}

/// `expr` with the parameters replaced by their values.
fn substitute(expr: &Expr, values: &[Expr]) -> Expr {
    let again = |a: &Expr| Box::new(substitute(a, values));
    match expr {
        Expr::Local(LocalId(id)) => values[usize::from(*id)].clone(),
        Expr::Const(..) | Expr::Global(_) => expr.clone(),
        Expr::Elem(id, a) => Expr::Elem(*id, again(a)),
        Expr::Table(id, a) => Expr::Table(*id, again(a)),
        Expr::Unary(op, a) => Expr::Unary(*op, again(a)),
        Expr::Cast(to, a) => match substitute(a, values) {
            Expr::Const(value, _) => Expr::Const(to.wrap(value.into()), *to),
            a => Expr::Cast(*to, Box::new(a)),
        },
        Expr::Binary(op, ty, a, b) => Expr::Binary(*op, *ty, again(a), again(b)),
        Expr::Compare(op, ty, a, b) => Expr::Compare(*op, *ty, again(a), again(b)),
        Expr::Logic(op, a, b) => Expr::Logic(*op, again(a), again(b)),
    }
}
