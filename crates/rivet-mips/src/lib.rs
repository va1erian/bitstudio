//! MIR to MIPS machine code, for the R3000 of a PlayStation and the VR4300 of a Nintendo 64.
//!
//! [`generate`] compiles a program to [`Item`]s, [`parse`] reads a runtime written
//! by hand into the same, and [`link`] puts them together at an address. Of the
//! consoles this crate knows only the instructions of their second processors, for the
//! runtimes: the hardware operations are calls to routines that it has under the names
//! of [`routine`].
//!
//! Both kinds of code are written as if every instruction were finished before the
//! next one begins. [`link`] adds what the [`Processor`] wants: something in the slot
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

/// What the code is for. Compiled code uses only instructions that all of them have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Processor {
    /// MIPS I, the lowest byte of a number first.
    R3000,
    /// MIPS III, the highest byte first.
    Vr4300,
}

impl Processor {
    /// The bytes of a number in memory.
    fn bytes(self, number: u32) -> [u8; 4] {
        match self {
            Processor::R3000 => number.to_le_bytes(),
            Processor::Vr4300 => number.to_be_bytes(),
        }
    }

    /// The bytes of the lower half of a number in memory.
    fn half(self, number: u16) -> [u8; 2] {
        match self {
            Processor::R3000 => number.to_le_bytes(),
            Processor::Vr4300 => number.to_be_bytes(),
        }
    }
}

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
