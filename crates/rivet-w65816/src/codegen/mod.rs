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
mod temps;
mod value16;
mod value32;
mod writer;

use rivet_mir::{Expr, Func, FuncId, Program, SourceLine, Ty};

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
    /// The source line of the statements being compiled.
    line: Option<SourceLine>,
    /// Where `too_deep` was first set.
    deep_line: Option<SourceLine>,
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
        line: None,
        deep_line: None,
    };
    generator.out.comment(&format!("fn {}", func.name));
    generator.out.place(&label(id));
    generator.block(&func.body);
    if func.ret.is_none() {
        generator.out.op("rtl");
    }
    if generator.too_deep {
        let place = generator.deep_line.map_or_else(String::new, |at| {
            let file = program.files.get(usize::from(at.file));
            format!(" ({}:{})", file.map_or("?", String::as_str), at.line)
        });
        return Err(format!("expression too deep in `{}`{place}", func.name));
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

    /// How many levels of operations `expr` has. The deeper of two operands is
    /// computed first, so that nothing is held while it is.
    fn height(expr: &Expr) -> u32 {
        match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => 0,
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                1 + Self::height(a)
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                1 + Self::height(a).max(Self::height(b))
            }
        }
    }

    /// Reserves `bytes` of temporary direct page; release with [`Gen::release`].
    fn temp(&mut self, bytes: u16) -> u16 {
        let at = crate::alloc::TEMPS + self.temps;
        self.temps += bytes;
        if self.temps > crate::alloc::TEMPS_SIZE {
            if !self.too_deep {
                self.deep_line = self.line;
            }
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
        self.out.release(crate::alloc::TEMPS + mark);
        self.temps = mark;
    }

    fn temp_pair(&mut self) -> Pair {
        let at = self.temp(4);
        [Operand::Mem(at), Operand::Mem(at + 2)]
    }
}
