//! Which locals hold a value that is still needed, and where.
//!
//! Two locals whose values are never needed at the same time may share a
//! place, and only what is needed after a call has to survive it.

use crate::{Expr, Func, LocalId, Stmt};

/// A set of the locals of one function.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalSet(Vec<u64>);

impl LocalSet {
    fn new(locals: usize) -> LocalSet {
        LocalSet(vec![0; locals.div_ceil(64)])
    }

    /// Whether `id` is in the set.
    pub fn contains(&self, id: LocalId) -> bool {
        self.0[id.index() / 64] >> (id.index() % 64) & 1 != 0
    }

    /// Adds `id`.
    pub fn insert(&mut self, id: LocalId) {
        self.0[id.index() / 64] |= 1 << (id.index() % 64);
    }

    /// Takes `id` out.
    pub fn remove(&mut self, id: LocalId) {
        self.0[id.index() / 64] &= !(1 << (id.index() % 64));
    }

    /// Adds everything in `other`.
    pub fn extend(&mut self, other: &LocalSet) {
        for (word, more) in self.0.iter_mut().zip(&other.0) {
            *word |= more;
        }
    }

    /// The members in ascending order.
    pub fn iter(&self) -> impl Iterator<Item = LocalId> + '_ {
        let all = 0..self.0.len() * 64;
        all.map(|i| LocalId(i as u16)).filter(|&i| self.contains(i))
    }

    fn read(&mut self, expr: &Expr) {
        match expr {
            Expr::Const(..) | Expr::Global(_) => {}
            Expr::Local(id) => self.insert(*id),
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.read(a);
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.read(a);
                self.read(b);
            }
        }
    }
}

/// What the lifetimes of a function's locals say.
#[derive(Clone, Debug)]
pub struct Liveness {
    /// For each local, those that may not share its place. A local does not
    /// conflict with one it is only a copy of.
    pub conflicts: Vec<LocalSet>,
    /// For each [`Stmt::Call`], in the order of the text, the locals whose
    /// values are needed after it, without the one that takes the result.
    pub across_calls: Vec<LocalSet>,
}

impl Liveness {
    /// Looks at one function.
    pub fn of(func: &Func) -> Liveness {
        let locals = func.locals.len();
        let none = LocalSet::new(locals);
        let mut found = Liveness {
            conflicts: vec![none.clone(); locals],
            across_calls: Vec::new(),
        };
        let nodes = nodes(&func.body, &none);
        let mut live = none.clone();
        let exits = Exits {
            end: &none,
            next: &none,
        };
        backwards(&nodes, &mut live, &exits, &mut |stmt, live| {
            found.statement(stmt, live);
        });
        found.across_calls.reverse();
        // The caller writes every parameter, needed or not.
        for param in (0..func.params).map(LocalId) {
            live.insert(param);
        }
        for param in (0..func.params).map(LocalId) {
            found.define(param, &live, None);
        }
        found
    }

    fn statement(&mut self, stmt: &Stmt, live: &LocalSet) {
        match stmt {
            Stmt::SetLocal(id, Expr::Local(from)) => self.define(*id, live, Some(*from)),
            Stmt::SetLocal(id, _) | Stmt::Hal(Some(id), ..) => self.define(*id, live, None),
            Stmt::Call(result, ..) => {
                let mut across = live.clone();
                if let Some(id) = result {
                    self.define(*id, live, None);
                    across.remove(*id);
                }
                self.across_calls.push(across);
            }
            _ => {}
        }
    }

    /// `id` is written while the values of `live` are needed.
    fn define(&mut self, id: LocalId, live: &LocalSet, copied: Option<LocalId>) {
        for other in live.iter().filter(|&o| o != id && Some(o) != copied) {
            self.conflicts[id.index()].insert(other);
            self.conflicts[other.index()].insert(id);
        }
    }
}

/// Statements, with what each loop needs of the time before it.
enum Node<'f> {
    Plain(&'f Stmt),
    If(&'f Expr, Vec<Node<'f>>, Vec<Node<'f>>),
    Loop {
        cond: Option<&'f Expr>,
        body: Vec<Node<'f>>,
        step: Vec<Node<'f>>,
        /// What the body and the step read before they write it, whatever
        /// comes after the loop.
        needs: LocalSet,
    },
}

fn nodes<'f>(body: &'f [Stmt], none: &LocalSet) -> Vec<Node<'f>> {
    let node = |stmt: &'f Stmt| match stmt {
        Stmt::If(cond, then, other) => Node::If(cond, nodes(then, none), nodes(other, none)),
        Stmt::Loop { cond, body, step } => {
            let (body, step) = (nodes(body, none), nodes(step, none));
            let mut needs = none.clone();
            iteration(&body, &step, &mut needs, none, &mut |_, _| {});
            Node::Loop {
                cond: cond.as_ref(),
                body,
                step,
                needs,
            }
        }
        _ => Node::Plain(stmt),
    };
    body.iter().map(node).collect()
}

/// What is needed at the places `break` and `continue` lead to.
struct Exits<'l> {
    end: &'l LocalSet,
    next: &'l LocalSet,
}

type See<'s> = dyn FnMut(&Stmt, &LocalSet) + 's;

/// Turns what is needed behind the step of a loop into what is needed in front
/// of its body.
fn iteration(
    body: &[Node<'_>],
    step: &[Node<'_>],
    live: &mut LocalSet,
    end: &LocalSet,
    see: &mut See<'_>,
) {
    let outside = Exits { end, next: end };
    backwards(step, live, &outside, see);
    let next = live.clone();
    backwards(body, live, &Exits { end, next: &next }, see);
}

/// Turns what is needed behind `nodes` into what is needed in front of them,
/// and calls `see` with every statement and what is needed behind it.
fn backwards(nodes: &[Node<'_>], live: &mut LocalSet, exits: &Exits<'_>, see: &mut See<'_>) {
    for node in nodes.iter().rev() {
        match node {
            Node::Plain(stmt) => {
                match stmt {
                    Stmt::Break => live.clone_from(exits.end),
                    Stmt::Continue => live.clone_from(exits.next),
                    Stmt::Return(_) => live.0.fill(0),
                    _ => see(stmt, live),
                }
                before(stmt, live);
            }
            Node::If(cond, then, other) => {
                let mut otherwise = live.clone();
                backwards(other, &mut otherwise, exits, see);
                backwards(then, live, exits, see);
                live.extend(&otherwise);
                live.read(cond);
            }
            Node::Loop {
                cond,
                body,
                step,
                needs,
            } => {
                let end = live.clone();
                // A later round may end the loop too, so what is needed after
                // it is needed all the way through.
                live.extend(needs);
                if let Some(cond) = cond {
                    live.read(cond);
                }
                let test = live.clone();
                iteration(body, step, live, &end, see);
                if cond.is_some() {
                    *live = test;
                }
            }
        }
    }
}

/// What a statement without others in it needs, given what is needed after it.
fn before(stmt: &Stmt, live: &mut LocalSet) {
    match stmt {
        Stmt::SetLocal(id, value) => {
            live.remove(*id);
            live.read(value);
        }
        Stmt::SetGlobal(_, value) | Stmt::Return(Some(value)) => live.read(value),
        Stmt::SetElem(_, index, value) => {
            live.read(index);
            live.read(value);
        }
        Stmt::Call(result, _, args) | Stmt::Hal(result, _, args) => {
            if let Some(id) = result {
                live.remove(*id);
            }
            args.iter().for_each(|arg| live.read(arg));
        }
        Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Return(None) | Stmt::Fail(_) => {}
        Stmt::If(..) | Stmt::Loop { .. } => unreachable!("these have nodes of their own"),
    }
}

#[cfg(test)]
mod tests;
