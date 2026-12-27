//! MIR to MIPS I machine code, for the R3000 of a PlayStation.
//!
//! [`generate`] compiles a program to [`Item`]s, [`parse`] reads a runtime written
//! by hand into the same, and [`link`] puts them together at an address. Of the
//! console this crate knows only the instructions of its second processor, for the
//! runtime: the hardware operations are calls to routines that it has under the names
//! of [`routine`].
//!
//! Both kinds of code are written as if every instruction were finished before the
//! next one begins. [`link`] adds what the processor wants: something in the slot
//! after each jump, and distance to what a load brings or the second processor gets.
#![forbid(unsafe_code)]

mod asm;
mod codegen;
mod delays;
mod inst;
mod link;
mod reg;

pub use asm::parse;
pub use codegen::{generate, routine};
pub use inst::{
    Branch, DataMemory, Geometry, Immediate, Inst, Memory, MulDiv, Part, Shift, ThreeReg, Transfer,
    Value,
};
pub use link::{Item, Linked, Section, link};
pub use reg::Reg;

/// The routine that divides fixed-point numbers, which generated code calls.
pub const MATH: &str = include_str!("math.s");

/// Why code cannot be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The program breaks a rule of the MIR or a limit of the processor.
    Invalid(String),
    /// A runtime cannot be read: the line, counted from 1, and what is wrong.
    Source(usize, String),
    /// Something names what is not there, or is too far from it.
    Link(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Invalid(what) => f.write_str(what),
            Error::Source(line, what) => write!(f, "line {line}: {what}"),
            Error::Link(what) => write!(f, "internal linker error: {what}"),
        }
    }
}

impl std::error::Error for Error {}
