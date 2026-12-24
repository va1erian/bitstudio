//! Keeps each function's busiest locals in `d3`-`d7`.
//!
//! Locals that are never needed at the same time share a register. Functions
//! are assigned callees first, so a caller can prefer registers that its
//! callees leave alone. A register that a callee does change is written back to
//! the local's address around the call, if the value is needed after it.

use rivet_mir::liveness::Liveness;
use rivet_mir::{Func, LocalId, Program};

use super::calls::CallGraph;
use super::usage::{ONCE, Usage};

/// The data registers that hold locals.
const REGISTERS: std::ops::RangeInclusive<u8> = 3..=7;

/// A local that has to be loaded back into its register after a call.
#[derive(Clone, Copy)]
pub(crate) struct Kept {
    pub local: LocalId,
    pub register: u8,
    /// Whether it has to be stored before the call. The address of a parameter
    /// that never changes holds its value anyway.
    pub store: bool,
}

#[derive(Default)]
pub(crate) struct Registers {
    /// The register of every local of every function, if it has one.
    pub locals: Vec<Vec<Option<u8>>>,
    /// What to keep around each call of every function, in the order of the
    /// text.
    pub kept: Vec<Vec<Vec<Kept>>>,
}

/// One function while its registers are chosen.
struct Chooser<'c> {
    usage: Usage,
    liveness: Liveness,
    /// Registers each function or its callees change, as a bit mask.
    clobbers: &'c [u8],
    params: usize,
    chosen: Vec<Option<u8>>,
}

impl Chooser<'_> {
    fn new<'c>(func: &Func, clobbers: &'c [u8]) -> Chooser<'c> {
        Chooser {
            usage: Usage::of(func),
            liveness: Liveness::of(func),
            clobbers,
            params: usize::from(func.params),
            chosen: vec![None; func.locals.len()],
        }
    }

    /// Whether `register` has to be loaded again after call number `call`.
    fn is_lost(&self, call: usize, local: LocalId, register: u8) -> bool {
        let (callee, _) = self.usage.calls[call];
        self.clobbers[callee.index()] & (1 << register) != 0
            && self.liveness.across_calls[call].contains(local)
    }

    /// Whether the address of `local` always holds its value.
    fn is_in_memory(&self, local: LocalId) -> bool {
        local.index() < self.params && !self.usage.written[local.index()]
    }

    /// The memory accesses that `local` in `register` causes.
    fn cost(&self, local: LocalId, register: u8) -> u64 {
        let each = if self.is_in_memory(local) { 1 } else { 2 };
        // A parameter in a register has to be loaded from its address first.
        let load = if local.index() < self.params { ONCE } else { 0 };
        (0..self.usage.calls.len())
            .filter(|&call| self.is_lost(call, local, register))
            .fold(load, |sum, call| {
                sum.saturating_add(self.usage.calls[call].1.saturating_mul(each))
            })
    }

    /// Gives registers to the locals, busiest first. `used` are the registers
    /// that callers lose anyway; returns what they lose in the end.
    fn choose(&mut self, mut used: u8) -> u8 {
        let mut order: Vec<usize> = (0..self.chosen.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.usage.locals[i]));
        for local in order.into_iter().map(|i| LocalId(i as u16)) {
            let conflicts = &self.liveness.conflicts[local.index()];
            let held = |r: u8| conflicts.iter().any(|c| self.chosen[c.index()] == Some(r));
            let best = REGISTERS
                .filter(|&r| !held(r))
                .map(|r| (self.cost(local, r), used & (1 << r) == 0, r))
                .min();
            if let Some((cost, _, register)) = best
                && self.usage.locals[local.index()] > cost
            {
                self.chosen[local.index()] = Some(register);
                used |= 1 << register;
            }
        }
        used
    }

    /// What to keep around each call.
    fn kept(&self) -> Vec<Vec<Kept>> {
        let around = |call| {
            let kept = |(i, register): (usize, &Option<u8>)| {
                let local = LocalId(i as u16);
                let register = register.filter(|&r| self.is_lost(call, local, r))?;
                let store = !self.is_in_memory(local);
                Some(Kept {
                    local,
                    register,
                    store,
                })
            };
            self.chosen.iter().enumerate().filter_map(kept).collect()
        };
        (0..self.usage.calls.len()).map(around).collect()
    }
}

pub(crate) fn assign(program: &Program, graph: &CallGraph) -> Registers {
    let count = program.funcs.len();
    let mut registers = Registers {
        locals: vec![Vec::new(); count],
        kept: vec![Vec::new(); count],
    };
    let mut clobbers = vec![0; count];
    for id in &graph.callees_first {
        let taken = graph.callees[id.index()]
            .iter()
            .fold(0, |mask, c| mask | clobbers[c.index()]);
        let mut chooser = Chooser::new(&program.funcs[id.index()], &clobbers);
        let lost = chooser.choose(taken);
        registers.kept[id.index()] = chooser.kept();
        registers.locals[id.index()] = chooser.chosen;
        clobbers[id.index()] = lost;
    }
    registers
}
