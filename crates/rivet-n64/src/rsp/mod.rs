//! The RSP: the assembler for the program that it runs, and that program.
//!
//! Unlike the runtime for the main processor, its source has every instruction where it
//! belongs, also those that a jump takes with it. Two on a line, with `|` between, begin at
//! the same time: one of each half of the processor.

mod asm;
mod ops;

pub use asm::{Microcode, assemble};
