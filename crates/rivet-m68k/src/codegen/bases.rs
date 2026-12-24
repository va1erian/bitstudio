//! Keeps the addresses of the busiest arrays in those of `a2`-`a6` that no loop
//! keeps a pointer in (see `walk`).
//!
//! They stay there while the program runs: nothing else in the generated code
//! uses these registers, and the runtime saves what it changes.

use std::collections::BTreeMap;

use rivet_mir::Program;

use super::Gen;
use super::calls::CallGraph;
use super::operand::absolute;
use super::usage::{Array, ONCE, Usage};

/// The address registers and what they point to.
pub(super) type Bases = Vec<(u8, Array)>;

/// Finds the arrays that a program uses most, as many as there are `registers`.
pub(super) fn assign(
    program: &Program,
    graph: &CallGraph,
    registers: impl Iterator<Item = u8>,
) -> Bases {
    // How often each function runs, roughly.
    let mut heat = vec![1u64; program.funcs.len()];
    let mut arrays: BTreeMap<Array, u64> = BTreeMap::new();
    for id in graph.callees_first.iter().rev() {
        let usage = Usage::of(&program.funcs[id.index()]);
        if usage.ends_frame {
            // It waits for the screen, however many places call it.
            heat[id.index()] = 1;
        }
        let times = heat[id.index()];
        for (callee, weight) in usage.calls {
            let calls = times.saturating_mul(weight).div_ceil(ONCE);
            heat[callee.index()] = heat[callee.index()].saturating_add(calls);
        }
        for (array, weight) in usage.arrays {
            let total = arrays.entry(array).or_default();
            *total = total.saturating_add(times.saturating_mul(weight));
        }
    }
    let mut order: Vec<_> = arrays.into_iter().collect();
    order.sort_by_key(|&(array, total)| (std::cmp::Reverse(total), array));
    let busiest = order.into_iter().map(|(array, _)| array);
    registers.zip(busiest).collect()
}

impl Gen<'_> {
    /// Points the registers at their arrays.
    pub(super) fn load_bases(&mut self) {
        for (register, array) in self.bases.clone() {
            let address = self.address(array);
            self.asm(format_args!("lea {address},a{register}"));
        }
    }

    /// An address register that points to `array`: one of its own, or else
    /// `scratch`.
    pub(super) fn base(&mut self, array: Array, scratch: u8) -> u8 {
        if let Some(&(register, _)) = self.bases.iter().find(|(_, a)| *a == array) {
            return register;
        }
        let address = self.address(array);
        self.asm(format_args!("lea {address},a{scratch}"));
        scratch
    }

    fn address(&self, array: Array) -> String {
        match array {
            Array::Global(id) => absolute(self.layout.globals[id.index()]),
            Array::Table(id) => format!("tbl{}", id.0),
        }
    }
}
