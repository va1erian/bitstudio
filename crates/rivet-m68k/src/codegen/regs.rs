//! Keeps each function's busiest locals in `d3`-`d7`.
//!
//! Functions are assigned callees first, so a caller can prefer registers that
//! its callees leave alone. A register a callee does clobber is written back
//! to the local's address around the call.

use rivet_mir::{Expr, Func, LocalId, Program, Stmt};

use super::calls::CallGraph;

/// The data registers that hold locals.
const REGISTERS: std::ops::RangeInclusive<u8> = 3..=7;

#[derive(Default)]
pub(crate) struct Registers {
    /// The register of every local of every function, if it has one.
    pub locals: Vec<Vec<Option<u8>>>,
    /// Registers each function or its callees change, as a bit mask.
    pub clobbers: Vec<u8>,
}

struct Usage {
    locals: Vec<u64>,
    calls: u64,
}

impl Usage {
    fn expr(&mut self, expr: &Expr, weight: u64) {
        match expr {
            Expr::Local(id) => self.local(*id, weight),
            Expr::Const(..) | Expr::Global(_) => {}
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.expr(a, weight)
            }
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

    fn block(&mut self, body: &[Stmt], weight: u64) {
        for stmt in body {
            match stmt {
                Stmt::Line(_) | Stmt::Break | Stmt::Continue => {}
                Stmt::SetLocal(id, value) => {
                    self.local(*id, weight);
                    self.expr(value, weight);
                }
                Stmt::SetGlobal(_, value) => self.expr(value, weight),
                Stmt::SetElem(_, index, value) => {
                    self.expr(index, weight);
                    self.expr(value, weight);
                }
                Stmt::Call(dst, _, args) => {
                    self.calls = self.calls.saturating_add(weight);
                    dst.iter().for_each(|&d| self.local(d, weight));
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::Hal(dst, _, args) => {
                    dst.iter().for_each(|&d| self.local(d, weight));
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::If(cond, then, other) => {
                    self.expr(cond, weight);
                    self.block(then, weight);
                    self.block(other, weight);
                }
                Stmt::Loop { cond, body, step } => {
                    let inner = weight.saturating_mul(8);
                    cond.iter().for_each(|c| self.expr(c, inner));
                    self.block(body, inner);
                    self.block(step, inner);
                }
                Stmt::Return(value) => value.iter().for_each(|v| self.expr(v, weight)),
            }
        }
    }
}

/// Chooses registers for one function; `taken` are those its callees change.
fn choose(func: &Func, taken: u8) -> Vec<Option<u8>> {
    let mut usage = Usage {
        locals: vec![0; func.locals.len()],
        calls: 0,
    };
    usage.block(&func.body, 1);
    let mut order: Vec<usize> = (0..func.locals.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(usage.locals[i]));
    let mut free: Vec<u8> = REGISTERS.collect();
    // Untouched registers first: they cost nothing around calls.
    free.sort_by_key(|r| taken & (1 << r) != 0);
    let mut chosen = vec![None; func.locals.len()];
    for local in order {
        let Some(&register) = free.first() else { break };
        let around_calls = if taken & (1 << register) != 0 {
            usage.calls.saturating_mul(2)
        } else {
            0
        };
        // A parameter in a register has to be loaded from its address first.
        let load = u64::from(local < usize::from(func.params));
        if usage.locals[local] > around_calls + load {
            chosen[local] = Some(register);
            free.remove(0);
        }
    }
    chosen
}

pub(crate) fn assign(program: &Program, graph: &CallGraph) -> Registers {
    let count = program.funcs.len();
    let mut registers = Registers {
        locals: vec![Vec::new(); count],
        clobbers: vec![0; count],
    };
    for id in &graph.callees_first {
        let taken = graph.callees[id.index()]
            .iter()
            .fold(0, |mask, c| mask | registers.clobbers[c.index()]);
        let chosen = choose(&program.funcs[id.index()], taken);
        registers.clobbers[id.index()] = chosen.iter().flatten().fold(taken, |m, r| m | 1 << r);
        registers.locals[id.index()] = chosen;
    }
    registers
}
