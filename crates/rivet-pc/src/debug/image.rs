//! A program built for debugging.

use rivet_mir::debug::{DebugInfo, FuncDebug};
use rivet_mir::{Program, SourceLine};

use super::check;
use crate::compile::{self, BuildError, Layout};
use crate::image::Image;

/// A compiled program with what a [`Debugger`](super::Debugger) needs to know
/// about it.
#[derive(Clone, Debug)]
pub struct DebugImage {
    pub(super) image: Image,
    pub(super) table: Table,
}

impl DebugImage {
    /// The program, the same that [`build`](crate::build) makes.
    pub fn image(&self) -> &Image {
        &self.image
    }

    /// The language's side of the program.
    pub fn info(&self) -> &DebugInfo {
        &self.table.info
    }
}

/// Compiles a program for the PC, to be debugged with `info`.
///
/// # Errors
///
/// When [`build`](crate::build) would fail, or `info` does not fit the program.
pub fn build_debug(program: &Program, info: DebugInfo) -> Result<DebugImage, BuildError> {
    let (image, layout) = compile::compile(program)?;
    check::fits(program, &info)?;
    Ok(DebugImage {
        image,
        table: Table::new(program, info, layout),
    })
}

/// Where a global is.
#[derive(Clone, Copy, Debug)]
pub(super) struct GlobalPlace {
    pub slot: u32,
    /// The number of elements of an array.
    pub len: Option<u32>,
}

/// The info and the compiler's map, which have been checked to fit each other.
#[derive(Clone, Debug)]
pub(super) struct Table {
    pub info: DebugInfo,
    pub files: Vec<String>,
    /// The line of the statement that starts at each instruction; line 0 where
    /// none does.
    starts: Vec<SourceLine>,
    /// Where each function begins; they lie one after the other.
    entries: Vec<u32>,
    /// The slot of local 0 of each function.
    locals: Vec<u32>,
    /// By [`GlobalId`](rivet_mir::GlobalId).
    pub globals: Vec<GlobalPlace>,
}

impl Table {
    fn new(program: &Program, info: DebugInfo, layout: Layout) -> Table {
        let globals = layout.globals.iter().zip(&program.globals);
        let globals = globals.map(|(&slot, global)| GlobalPlace {
            slot,
            len: global.len.map(u32::from),
        });
        let mut table = Table {
            files: program.files.clone(),
            starts: vec![SourceLine::default(); layout.code_len as usize],
            entries: layout.entries,
            locals: layout.locals,
            globals: globals.collect(),
            info,
        };
        // The library has lines too, but no statements.
        for (pc, at) in layout.statements {
            let pc = pc as usize;
            if table.func_at(pc).and_then(|f| table.func(f)).is_some() {
                table.starts[pc] = at;
            }
        }
        table
    }

    /// The function with the instruction at `pc`.
    pub fn func_at(&self, pc: usize) -> Option<usize> {
        if pc >= self.starts.len() {
            return None;
        }
        let after = self.entries.partition_point(|&e| e as usize <= pc);
        after.checked_sub(1)
    }

    /// What the table says about a function of the program.
    pub fn func(&self, func: usize) -> Option<&FuncDebug> {
        self.info.funcs.get(func)?.as_ref()
    }

    /// Whether `pc` is the first instruction of `func`.
    pub fn is_entry(&self, func: usize, pc: usize) -> bool {
        self.entries.get(func).is_some_and(|&e| e as usize == pc)
    }

    /// The line of the statement that starts at `pc`.
    pub fn statement(&self, pc: usize) -> Option<SourceLine> {
        self.starts.get(pc).copied().filter(|at| at.line != 0)
    }

    /// All statements, with their address.
    pub fn statements(&self) -> impl Iterator<Item = (usize, SourceLine)> + '_ {
        (0..self.starts.len()).filter_map(|pc| Some((pc, self.statement(pc)?)))
    }

    /// The slot of a local of `func`.
    pub fn local_slot(&self, func: usize, local: usize) -> u32 {
        self.locals[func] + local as u32
    }
}
