//! MIR to 65816 assembly.
//!
//! A, X and Y stay 16 bits wide. Every scalar is a word (two words for
//! `I32`), a `U8` zero-extended, at a fixed address; there are no stack frames.
//! Arrays are words indexed by X = 2 * index, with `I32` arrays split into a
//! low-word plane followed by a high-word plane.

mod branch;
mod call;
mod leaf;
mod stmt;
mod value16;
mod value32;
mod writer;

use rivet_mir::{Func, FuncId, Program, Ty};

use crate::alloc::Allocation;
pub(crate) use writer::Operand;
use writer::Writer;

/// A pair of word operands holding an `I32`, low word first.
pub(crate) type Pair = [Operand; 2];

/// Code generation state for one function.
pub(crate) struct Gen<'p> {
    program: &'p Program,
    id: FuncId,
    func: &'p Func,
    alloc: &'p Allocation,
    out: Writer,
    /// Bytes of expression temporaries in use.
    temps: u16,
    /// Break and continue labels of the enclosing loops.
    loops: Vec<(String, String)>,
    /// Set when an expression needs more temporaries than there are.
    too_deep: bool,
}

/// The assembly of function `id`, starting with its label. `Err` names what
/// could not be compiled.
pub(crate) fn function(
    program: &Program,
    alloc: &Allocation,
    id: FuncId,
) -> Result<String, String> {
    let func = &program.funcs[id.index()];
    let mut generator = Gen {
        program,
        id,
        func,
        alloc,
        out: Writer::default(),
        temps: 0,
        loops: Vec::new(),
        too_deep: false,
    };
    generator.out.comment(&format!("fn {}", func.name));
    generator.out.place(&label(id));
    generator.block(&func.body);
    if func.ret.is_none() {
        generator.out.op("rtl");
    }
    if generator.too_deep {
        return Err(format!("expression too deep in `{}`", func.name));
    }
    Ok(generator.out.text)
}

/// The assembly label of a function.
pub(crate) fn label(id: FuncId) -> String {
    format!("f{}", id.0)
}

/// The assembly label of a ROM table (its `I32` high plane adds `_hi`).
pub(crate) fn table_label(table: usize) -> String {
    format!("table{table}")
}

impl Gen<'_> {
    fn type_of(&self, expr: &rivet_mir::Expr) -> Ty {
        self.program.type_of(self.func, expr)
    }

    /// Reserves `bytes` of temporary direct page; release with [`Gen::release`].
    fn temp(&mut self, bytes: u16) -> u16 {
        let at = crate::alloc::TEMPS + self.temps;
        self.temps += bytes;
        if self.temps > crate::alloc::TEMPS_SIZE {
            self.too_deep = true;
            self.temps -= bytes;
            return crate::alloc::TEMPS;
        }
        at
    }

    /// The current temporary depth, to be restored by [`Gen::release`].
    fn mark(&self) -> u16 {
        self.temps
    }

    fn release(&mut self, mark: u16) {
        self.temps = mark;
    }

    fn temp_pair(&mut self) -> Pair {
        let at = self.temp(4);
        [Operand::Mem(at), Operand::Mem(at + 2)]
    }
}
