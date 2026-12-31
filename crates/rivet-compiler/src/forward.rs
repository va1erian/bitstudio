//! Computes a value where it is used, if that is once and right away.
//!
//! Lowering gives the result of every call a local of its own. On a console it
//! would be written to memory only to be read by the next statement.

use rivet_mir::{Expr, Func, Global, GlobalId, LocalId, Stmt, Table};

use crate::fold;

/// Where a constant may go. A program may have an index that is out of range, at
/// which a PC stops; a console reads whatever is there. But a backend works out
/// the place of a constant one, and there may be none that far away.
#[derive(Clone, Copy)]
pub struct Arrays<'a> {
    pub globals: &'a [Global],
    pub tables: &'a [Table],
}

impl Arrays<'_> {
    /// Whether all constant indices in `expr` are in range.
    pub fn hold(self, expr: &Expr) -> bool {
        !fold::any(expr, &mut |e| match e {
            Expr::Elem(id, index) => !self.has(*id, index),
            Expr::Table(id, index) => !within(index, self.tables[id.index()].data.len()),
            _ => false,
        })
    }

    fn has(self, array: GlobalId, index: &Expr) -> bool {
        within(index, self.globals[array.index()].len.unwrap_or(1).into())
    }
}

fn within(index: &Expr, len: usize) -> bool {
    fold::constant(index).is_none_or(|at| usize::try_from(at).is_ok_and(|at| at < len))
}

/// Moves values into the next statement, as long as the expressions there have
/// at most `most` nodes.
pub fn values(func: &mut Func, arrays: Arrays, most: usize) {
    let mut reads = vec![0; func.locals.len()];
    count(&mut func.body, &mut reads);
    settle(&mut func.body, &reads, &|stmt, id, value| {
        take(stmt, id, value, arrays, most)
    });
}

/// The expressions a statement computes, without those of the statements in it.
fn own(stmt: &mut Stmt) -> Vec<&mut Expr> {
    match stmt {
        Stmt::SetLocal(_, a) | Stmt::SetGlobal(_, a) | Stmt::Return(Some(a)) => vec![a],
        Stmt::If(cond, ..) => vec![cond],
        Stmt::Loop { cond, .. } => cond.iter_mut().collect(),
        Stmt::SetElem(_, index, value) => vec![index, value],
        Stmt::Call(_, _, args) | Stmt::Hal(_, _, args) => args.iter_mut().collect(),
        Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Return(None) | Stmt::Fail(_) => {
            Vec::new()
        }
    }
}

fn count(body: &mut [Stmt], reads: &mut [usize]) {
    for stmt in body {
        for expr in own(stmt) {
            fold::count_reads(expr, reads);
        }
        if let Stmt::If(_, a, b)
        | Stmt::Loop {
            body: a, step: b, ..
        } = stmt
        {
            count(a, reads);
            count(b, reads);
        }
    }
}

/// `take` puts a value in place of a local in a statement, if that can be.
fn settle(
    body: &mut Vec<Stmt>,
    reads: &[usize],
    take: &impl Fn(&mut Stmt, LocalId, &Expr) -> bool,
) {
    // From the end, so that a chain of values moves as a whole.
    for at in (0..body.len()).rev() {
        if let Stmt::If(_, a, b)
        | Stmt::Loop {
            body: a, step: b, ..
        } = &mut body[at]
        {
            settle(a, reads, take);
            settle(b, reads, take);
        }
        let (before, after) = body.split_at_mut(at + 1);
        let Stmt::SetLocal(id, value) = &before[at] else {
            continue;
        };
        let next = after.iter_mut().find(|s| !matches!(s, Stmt::Line(_)));
        if reads[id.index()] == 1 && next.is_some_and(|next| take(next, *id, value)) {
            body.remove(at);
        }
    }
}

fn take(stmt: &mut Stmt, id: LocalId, value: &Expr, arrays: Arrays, most: usize) -> bool {
    // A loop computes its condition again and again.
    if matches!(stmt, Stmt::Loop { .. }) {
        return false;
    }
    let array = match stmt {
        Stmt::SetElem(array, ..) => Some(*array),
        _ => None,
    };
    let reads = |expr: &Expr| fold::any(expr, &mut |e| *e == Expr::Local(id));
    let mut own = own(stmt).into_iter().enumerate();
    let Some((at, place)) = own.find(|(_, expr)| reads(expr)) else {
        return false;
    };
    let new = fold::with_locals(place, &|local| {
        if local == id {
            value.clone()
        } else {
            Expr::Local(local)
        }
    });
    // The first expression is the index, where there is an array.
    let inside = at > 0 || array.is_none_or(|array| arrays.has(array, &new));
    let fits = inside && arrays.hold(&new) && fold::nodes(&new) <= most;
    if fits {
        *place = new;
    }
    fits
}
