//! Estimates how often a function uses its variables.

use std::collections::BTreeMap;

use rivet_mir::{Expr, Func, FuncId, GlobalId, HalOp, LocalId, Stmt, TableId, is_outer_half};

/// The weight of what runs once per call.
pub(super) const ONCE: u64 = 64;

/// Something that is read by an index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Array {
    Global(GlobalId),
    Table(TableId),
}

/// How much a function uses what might get a register.
pub(super) struct Usage {
    pub locals: Vec<u64>,
    /// Which locals are written.
    pub written: Vec<bool>,
    /// The function called and how often, for each call in the text.
    pub calls: Vec<(FuncId, u64)>,
    /// Accesses to arrays by a computed index.
    pub arrays: BTreeMap<Array, u64>,
    /// Whether it waits for the end of the frame itself.
    pub ends_frame: bool,
}

impl Usage {
    pub fn of(func: &Func) -> Usage {
        let count = func.locals.len();
        let mut usage = Usage {
            locals: vec![0; count],
            written: vec![false; count],
            calls: Vec::new(),
            arrays: BTreeMap::new(),
            ends_frame: false,
        };
        usage.block(&func.body, ONCE);
        usage
    }

    fn array(&mut self, array: Array, index: &Expr, weight: u64) {
        if !matches!(index, Expr::Const(..)) {
            let count = self.arrays.entry(array).or_default();
            *count = count.saturating_add(weight);
            self.expr(index, weight);
        }
    }

    fn expr(&mut self, expr: &Expr, weight: u64) {
        match expr {
            Expr::Local(id) => self.local(*id, weight),
            Expr::Const(..) | Expr::Global(_) => {}
            Expr::Elem(id, index) => self.array(Array::Global(*id), index, weight),
            Expr::Table(id, index) => self.array(Array::Table(*id), index, weight),
            Expr::Unary(_, a) | Expr::Cast(_, a) => self.expr(a, weight),
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.expr(a, weight);
                self.expr(b, weight);
            }
        }
    }

    fn local(&mut self, id: LocalId, weight: u64) {
        let count = &mut self.locals[id.index()];
        *count = count.saturating_add(weight);
    }

    fn write(&mut self, id: LocalId, weight: u64) {
        self.local(id, weight);
        self.written[id.index()] = true;
    }

    fn block(&mut self, body: &[Stmt], weight: u64) {
        for stmt in body {
            match stmt {
                Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Fail(_) => {}
                Stmt::SetLocal(id, value) => {
                    self.write(*id, weight);
                    self.expr(value, weight);
                }
                Stmt::SetGlobal(_, value) => self.expr(value, weight),
                Stmt::SetElem(id, index, value) => {
                    self.array(Array::Global(*id), index, weight);
                    self.expr(value, weight);
                }
                Stmt::Call(dst, callee, args) => {
                    self.calls.push((*callee, weight));
                    dst.iter().for_each(|&d| self.write(d, weight));
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::Hal(dst, op, args) => {
                    self.ends_frame |= *op == HalOp::EndFrame;
                    dst.iter().for_each(|&d| self.write(d, weight));
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::If(cond, then, other) => {
                    self.expr(cond, weight);
                    // One of two ways, and often neither.
                    let branch = (weight / 2).max(1);
                    self.block(then, branch);
                    self.block(other, branch);
                }
                Stmt::Loop { cond, body, step } => {
                    // 2 makes up for the `if` that an outer half has around the inner one.
                    let times = if is_outer_half(body) { 2 } else { 8 };
                    let inner = weight.saturating_mul(times);
                    cond.iter().for_each(|c| self.expr(c, inner));
                    self.block(body, inner);
                    self.block(step, inner);
                }
                Stmt::Return(value) => value.iter().for_each(|v| self.expr(v, weight)),
            }
        }
    }
}
