//! MIR to 68000 assembly.
//!
//! Conventions of the generated code: values are computed in `d0`-`d2`, the
//! busiest locals live in `d3`-`d7`, `a0`/`a1` are scratch, loops keep pointers
//! in `a2`-`a6`, of which those that no loop needs point to the busiest arrays,
//! and functions return in `d0`. A `U8` value fills the low word of its register
//! with zeros above it; `U16`/`I16` use the low word only.

mod bases;
mod binary;
mod calls;
mod cond;
pub(crate) mod data;
mod expr;
mod fixed;
mod layout;
mod muldiv;
mod operand;
mod peephole;
mod regs;
mod stmt;
mod store;
mod usage;
mod walk;

use std::fmt::Write as _;

use rivet_mir::footprint::Area;
use rivet_mir::{Expr, Func, FuncId, Program, Ty};

use crate::BuildError;
use layout::HIGH;

/// Code and data for a program, ready to follow the runtime.
pub(crate) struct Generated {
    pub text: String,
    pub ram: Area,
}

/// The state of generating one program.
struct Gen<'p> {
    program: &'p Program,
    layout: layout::Layout,
    registers: regs::Registers,
    bases: bases::Bases,
    walks: walk::Walks,
    out: String,
    /// The function being generated.
    func: FuncId,
    /// Which of `d0`-`d2` are not holding a value, as a bit mask.
    free: u8,
    labels: u32,
    /// How many calls of the function have been generated.
    calls: usize,
    /// The `continue` and `break` labels of the enclosing loops.
    loops: Vec<(String, String)>,
    peephole: peephole::Peephole,
}

impl<'p> Gen<'p> {
    /// Appends an instruction.
    fn asm(&mut self, text: impl std::fmt::Display) {
        if let Some(text) = self.peephole.filter(text.to_string()) {
            let _ = writeln!(self.out, "    {text}");
        }
    }

    /// A fresh label.
    fn label(&mut self) -> String {
        self.labels += 1;
        format!("x{}", self.labels)
    }

    fn place(&mut self, label: &str) {
        self.peephole.forget();
        let _ = writeln!(self.out, "{label}:");
    }

    fn function(&self) -> &'p Func {
        &self.program.funcs[self.func.index()]
    }

    fn type_of(&self, expr: &Expr) -> Ty {
        self.program.type_of(self.function(), expr)
    }

    /// Claims a free temporary register.
    fn take(&mut self) -> Option<u8> {
        let register = (0..3).find(|r| self.free & (1 << r) != 0)?;
        self.free &= !(1 << register);
        Some(register)
    }

    fn release(&mut self, register: u8) {
        if register < 3 {
            self.free |= 1 << register;
        }
    }
}

pub(crate) fn generate(program: &Program) -> Result<Generated, BuildError> {
    let graph = calls::call_graph(program)?;
    let layout = layout::layout(program, &graph)?;
    let ram = layout.ram.clone();
    let walks = walk::plan(program, &graph, &layout);
    let mut generator = Gen {
        program,
        registers: regs::assign(program, &graph),
        bases: bases::assign(program, &graph, walks.unused()),
        walks,
        layout,
        out: String::new(),
        func: program.entry,
        free: 0b111,
        labels: 0,
        calls: 0,
        loops: Vec::new(),
        peephole: peephole::Peephole::default(),
    };
    generator.symbols();
    generator.game_init();
    for id in 0..program.funcs.len() {
        generator.func = FuncId(id as u16);
        generator.function_body();
    }
    generator.tables();
    let canvas = (program.assets.canvas, generator.layout.canvas);
    crate::canvas::constants(&mut generator.out, canvas.0, canvas.1, data::MAX_TILES)?;
    data::assets(&mut generator.out, program)?;
    crate::streams::records(
        &mut generator.out,
        &program.assets,
        generator.layout.streams,
    )?;
    Ok(Generated {
        text: generator.out,
        ram,
    })
}
