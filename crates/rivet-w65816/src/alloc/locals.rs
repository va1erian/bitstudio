//! The direct page goes to the variables used most, in loops above all.

use rivet_mir::{Expr, Program, Stmt, is_outer_half};

use super::{LOCALS, STACK, words};
use crate::BuildError;

const DIRECT: (u16, u16) = (LOCALS, 0x100);
const ABSOLUTE: (u16, u16) = (0x100, STACK);

/// The result of [`place`]; `globals` is `Some` for those in the direct page.
pub(super) struct Placed {
    pub globals: Vec<Option<u16>>,
    pub locals: Vec<Vec<u16>>,
}

/// Uses of each variable, weighted by loop depth.
#[derive(Default)]
struct Uses {
    locals: Vec<u64>,
    globals: Vec<u64>,
    calls: Vec<(usize, u64)>,
}

impl Uses {
    fn block(&mut self, body: &[Stmt], weight: u64) {
        for stmt in body {
            match stmt {
                Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Fail(_) => {}
                Stmt::SetLocal(id, value) => {
                    add(&mut self.locals[id.index()], weight);
                    self.expr(value, weight);
                }
                Stmt::SetGlobal(id, value) => {
                    add(&mut self.globals[id.index()], weight);
                    self.expr(value, weight);
                }
                Stmt::SetElem(_, index, value) => {
                    self.expr(index, weight);
                    self.expr(value, weight);
                }
                Stmt::Call(result, callee, args) => {
                    self.calls.push((callee.index(), weight));
                    if let Some(result) = result {
                        add(&mut self.locals[result.index()], weight);
                    }
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::Hal(result, _, args) => {
                    if let Some(result) = result {
                        add(&mut self.locals[result.index()], weight);
                    }
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::If(cond, then, other) => {
                    self.expr(cond, weight);
                    self.block(then, weight);
                    self.block(other, weight);
                }
                Stmt::Loop { cond, body, step } => {
                    let times = if is_outer_half(body) { 1 } else { 16 };
                    let inner = weight.saturating_mul(times);
                    if let Some(cond) = cond {
                        self.expr(cond, inner);
                    }
                    self.block(body, inner);
                    self.block(step, inner);
                }
                Stmt::Return(value) => {
                    if let Some(value) = value {
                        self.expr(value, weight);
                    }
                }
            }
        }
    }

    fn expr(&mut self, expr: &Expr, weight: u64) {
        match expr {
            Expr::Const(..) => {}
            Expr::Local(id) => add(&mut self.locals[id.index()], weight),
            Expr::Global(id) => add(&mut self.globals[id.index()], weight),
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.expr(a, weight);
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.expr(a, weight);
                self.expr(b, weight);
            }
        }
    }
}

/// Loops can be nested so deeply that a weight is as large as a number gets.
fn add(uses: &mut u64, weight: u64) {
    *uses = uses.saturating_add(weight);
}

/// Functions in an order where callers come before callees, with whether
/// each one can reach each other one. Fails on recursion, which MIR forbids.
fn call_graph(uses: &[Uses]) -> Result<(Vec<usize>, Vec<Vec<bool>>), BuildError> {
    let count = uses.len();
    let mut reach = vec![vec![false; count]; count];
    let mut state = vec![0u8; count];
    let mut order = Vec::with_capacity(count);
    for root in 0..count {
        let mut stack = vec![(root, false)];
        while let Some((f, done)) = stack.pop() {
            if done {
                let mut all = vec![false; count];
                for &(callee, _) in &uses[f].calls {
                    all[callee] = true;
                    for (any, &further) in all.iter_mut().zip(&reach[callee]) {
                        *any |= further;
                    }
                }
                reach[f] = all;
                state[f] = 2;
                order.push(f);
            } else if state[f] == 0 {
                state[f] = 1;
                stack.push((f, true));
                for &(callee, _) in &uses[f].calls {
                    match state.get(callee) {
                        Some(0) => stack.push((callee, false)),
                        Some(1) => {
                            return Err(BuildError::Invalid("a function calls itself".into()));
                        }
                        Some(_) => {}
                        None => {
                            return Err(BuildError::Invalid("call of a missing function".into()));
                        }
                    }
                }
            }
        }
    }
    order.reverse();
    Ok((order, reach))
}

/// The lowest free address of `size` bytes in `range`.
fn fit(taken: &[(u16, u16)], range: (u16, u16), size: u16) -> Option<u16> {
    let mut at = range.0;
    loop {
        if at + size > range.1 {
            return None;
        }
        match taken
            .iter()
            .find(|(from, to)| *from < at + size && at < *to)
        {
            Some((_, to)) => at = *to,
            None => return Some(at),
        }
    }
}

pub(super) fn place(program: &Program) -> Result<Placed, BuildError> {
    let mut uses: Vec<Uses> = program
        .funcs
        .iter()
        .map(|func| {
            let mut uses = Uses {
                locals: vec![0; func.locals.len()],
                globals: vec![0; program.globals.len()],
                calls: Vec::new(),
            };
            uses.block(&func.body, 1);
            uses
        })
        .collect();
    let (order, reach) = call_graph(&uses)?;
    // How often each function runs, roughly.
    let mut heat = vec![1u64; uses.len()];
    for &f in &order {
        for &(callee, weight) in &uses[f].calls {
            let calls = heat[f].saturating_mul(weight).min(1 << 40);
            heat[callee] = heat[callee].saturating_add(calls);
        }
    }
    let mut global_weight = vec![0u64; program.globals.len()];
    for (f, uses) in uses.iter_mut().enumerate() {
        for w in &mut uses.locals {
            *w = w.saturating_mul(heat[f]);
        }
        for (total, w) in global_weight.iter_mut().zip(&uses.globals) {
            *total = total.saturating_add(w.saturating_mul(heat[f]));
        }
    }

    // (weight, owning function or None for a global, index)
    let mut order: Vec<(u64, Option<usize>, usize)> = Vec::new();
    for (f, uses) in uses.iter().enumerate() {
        order.extend(
            uses.locals
                .iter()
                .enumerate()
                .map(|(i, &w)| (w, Some(f), i)),
        );
    }
    for (i, global) in program.globals.iter().enumerate() {
        if global.len.is_none() {
            order.push((global_weight[i], None, i));
        }
    }
    order.sort_by_key(|&(weight, f, i)| (std::cmp::Reverse(weight), f, i));

    let mut placed = Placed {
        globals: vec![None; program.globals.len()],
        locals: program
            .funcs
            .iter()
            .map(|f| vec![0; f.locals.len()])
            .collect(),
    };
    // Ranges held by each function's locals, and by globals (kept by all).
    let mut held: Vec<Vec<(u16, u16)>> = vec![Vec::new(); uses.len()];
    let mut everywhere: Vec<(u16, u16)> = Vec::new();
    for (_, owner, i) in order {
        match owner {
            None => {
                let size = words(program.globals[i].ty);
                let taken: Vec<_> = held.iter().flatten().chain(&everywhere).copied().collect();
                if let Some(at) = fit(&taken, DIRECT, size) {
                    placed.globals[i] = Some(at);
                    everywhere.push((at, at + size));
                }
            }
            Some(f) => {
                let size = words(program.funcs[f].locals[i]);
                let mut taken = everywhere.clone();
                for (g, ranges) in held.iter().enumerate() {
                    if g == f || reach[f][g] || reach[g][f] {
                        taken.extend(ranges);
                    }
                }
                let at = fit(&taken, DIRECT, size)
                    .or_else(|| fit(&taken, ABSOLUTE, size))
                    .ok_or_else(|| {
                        BuildError::TooLarge("local variables do not fit in work RAM".into())
                    })?;
                placed.locals[f][i] = at;
                held[f].push((at, at + size));
            }
        }
    }
    Ok(placed)
}
