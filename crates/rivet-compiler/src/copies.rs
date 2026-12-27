//! Lets a variable share the place of the one it is a copy of.
//!
//! Lowering saves the bounds of a range, the result of an `if` and the like in
//! locals of their own, which mostly end in one move into another local.

use rivet_mir::liveness::{Liveness, LocalSet};
use rivet_mir::{Expr, Func, LocalId, Stmt};

/// Gives locals that are copies of each other, and never differ while both are
/// needed, one place, and drops the copying.
pub fn merge(func: &mut Func) {
    let mut copies = Vec::new();
    find(&func.body, &mut copies);
    if copies.is_empty() {
        return;
    }
    let mut places = Places {
        conflicts: Liveness::of(func).conflicts,
        of: (0..func.locals.len() as u16).map(LocalId).collect(),
    };
    for (a, b) in copies {
        if func.locals[a.index()] == func.locals[b.index()] {
            places.join(a, b);
        }
    }
    rename(&mut func.body, &places.of);
}

struct Places {
    conflicts: Vec<LocalSet>,
    /// The local whose place each one has.
    of: Vec<LocalId>,
}

impl Places {
    fn join(&mut self, a: LocalId, b: LocalId) {
        let (a, b) = (self.of[a.index()], self.of[b.index()]);
        // Parameters come first, and have to stay where the caller puts them.
        let (keep, drop) = (a.min(b), a.max(b));
        if keep == drop || self.conflicts[keep.index()].contains(drop) {
            return;
        }
        let more = self.conflicts[drop.index()].clone();
        for other in more.iter() {
            self.conflicts[other.index()].insert(keep);
        }
        self.conflicts[keep.index()].extend(&more);
        for place in self.of.iter_mut().filter(|place| **place == drop) {
            *place = keep;
        }
    }
}

/// Collects the pairs of locals of which one is set to the other.
fn find(body: &[Stmt], copies: &mut Vec<(LocalId, LocalId)>) {
    for stmt in body {
        match stmt {
            Stmt::SetLocal(to, Expr::Local(from)) => copies.push((*to, *from)),
            Stmt::If(_, then, other) => {
                find(then, copies);
                find(other, copies);
            }
            Stmt::Loop { body, step, .. } => {
                find(body, copies);
                find(step, copies);
            }
            _ => {}
        }
    }
}

fn rename(body: &mut Vec<Stmt>, places: &[LocalId]) {
    let to = |id: &mut LocalId| *id = places[id.index()];
    for stmt in body.iter_mut() {
        match stmt {
            Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Return(None) | Stmt::Fail(_) => {}
            Stmt::SetLocal(id, value) => {
                to(id);
                rename_expr(value, places);
            }
            Stmt::SetGlobal(_, value) | Stmt::Return(Some(value)) => rename_expr(value, places),
            Stmt::SetElem(_, index, value) => {
                rename_expr(index, places);
                rename_expr(value, places);
            }
            Stmt::Call(result, _, args) | Stmt::Hal(result, _, args) => {
                result.iter_mut().for_each(to);
                args.iter_mut().for_each(|arg| rename_expr(arg, places));
            }
            Stmt::If(cond, then, other) => {
                rename_expr(cond, places);
                rename(then, places);
                rename(other, places);
            }
            Stmt::Loop { cond, body, step } => {
                cond.iter_mut().for_each(|cond| rename_expr(cond, places));
                rename(body, places);
                rename(step, places);
            }
        }
    }
    body.retain(|stmt| !matches!(stmt, Stmt::SetLocal(to, Expr::Local(from)) if to == from));
}

fn rename_expr(expr: &mut Expr, places: &[LocalId]) {
    match expr {
        Expr::Const(..) | Expr::Global(_) => {}
        Expr::Local(id) => *id = places[id.index()],
        Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
            rename_expr(a, places);
        }
        Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
            rename_expr(a, places);
            rename_expr(b, places);
        }
    }
}

#[cfg(test)]
mod tests;
