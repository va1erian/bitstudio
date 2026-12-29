//! A program built for debugging.

use serde::{Deserialize, Serialize};
use std::sync::Arc;

use rivet_mir::debug::{DebugInfo, FuncDebug, SystemInfo};
use rivet_mir::{Program, SourceLine, Stmt};

use super::check;
use crate::compile::{self, BuildError, Layout};
use crate::image::Image;
use crate::op::Op;

/// A compiled program with what a [`Debugger`](super::Debugger) needs to know
/// about it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DebugImage {
    #[serde(with = "as_bytes")]
    pub(super) image: Arc<Image>,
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

/// The program in a [`DebugImage`] that is sent somewhere: in the form of a game's
/// file, which is checked when it is read.
mod as_bytes {
    use super::{Arc, Image};
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    pub fn serialize<S: Serializer>(image: &Arc<Image>, to: S) -> Result<S::Ok, S::Error> {
        image.to_bytes().serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Arc<Image>, D::Error> {
        let bytes = Vec::<u8>::deserialize(from)?;
        Image::from_bytes(&bytes)
            .map(Arc::new)
            .map_err(D::Error::custom)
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
    let table = Table::new(program, &image.code, info, layout);
    let image = Arc::new(image);
    Ok(DebugImage { image, table })
}

/// Where a global is.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(super) struct GlobalPlace {
    pub slot: u32,
    /// The number of elements of an array.
    pub len: Option<u32>,
}

/// The info and the compiler's map, which have been checked to fit each other.
#[derive(Clone, Debug, Serialize, Deserialize)]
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
    /// The first instruction of each system's body.
    bodies: Vec<usize>,
}

impl Table {
    fn new(program: &Program, code: &[Op], info: DebugInfo, layout: Layout) -> Table {
        let globals = layout.globals.iter().zip(&program.globals);
        let globals = globals.map(|(&slot, global)| GlobalPlace {
            slot,
            len: global.len.map(u32::from),
        });
        let bodies = info.systems.iter();
        let bodies = bodies.map(|s| body_start(program, code, &layout.entries, s));
        let mut table = Table {
            bodies: bodies.collect(),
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

    /// The first instruction of a system's body, after its condition if it has
    /// one.
    pub fn body_of(&self, system: usize) -> usize {
        self.bodies.get(system).copied().unwrap_or(usize::MAX)
    }

    /// The first instruction of a function.
    pub fn entry(&self, func: usize) -> Option<u32> {
        self.entries.get(func).copied()
    }

    /// The slot of a local of `func`.
    pub fn local_slot(&self, func: usize, local: usize) -> u32 {
        self.locals[func] + local as u32
    }
}

/// Where the body of a system begins: after the return that the compiler makes
/// for a condition that does not hold.
fn body_start(program: &Program, code: &[Op], entries: &[u32], system: &SystemInfo) -> usize {
    let func = system.func.index();
    let entry = entries[func] as usize;
    if !system.conditional {
        return entry;
    }
    let guarded = program.funcs[func].body.iter().any(|stmt| match stmt {
        Stmt::If(_, then, other) => then.is_empty() && matches!(other[..], [Stmt::Return(None)]),
        _ => false,
    });
    if !guarded {
        return entry;
    }
    // A condition has no return of its own, so the first is the guard's. It is
    // there even when the condition is a constant.
    let code = code.iter().enumerate().skip(entry);
    let mut returns = code.filter(|(_, op)| matches!(op, Op::Ret { .. }));
    returns.next().map_or(usize::MAX, |(pc, _)| pc + 1)
}
