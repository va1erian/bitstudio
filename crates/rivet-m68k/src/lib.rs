//! The Mega Drive backend: MIR to a bootable ROM image.
//!
//! [`build`] turns a program into 68000 assembly, assembles it together with
//! the runtime in `runtime/*.s` and fills in the cartridge header. No external
//! tools are involved.
#![forbid(unsafe_code)]

pub mod asm;
mod canvas;
mod codegen;
mod line_ends;
mod rom;
mod samples;
mod streams;
mod tables;

use std::collections::HashMap;

use rivet_mir::Program;
use rivet_mir::footprint::Footprint;

/// A built cartridge.
#[derive(Clone, Debug)]
pub struct Rom {
    /// The image, ready for an emulator or a flash cartridge.
    pub bytes: Vec<u8>,
    /// The assembled source with addresses and bytes.
    pub listing: String,
    /// Bytes of work RAM in use, stack reservation included.
    pub ram_used: u32,
    /// What takes the console's memories. Its ROM is without padding.
    pub footprint: Footprint,
    /// Addresses and constants by name. `g<n>` is global `n`, `l<f>_<n>` a
    /// local of function `f` and `fn<f>` its code.
    pub symbols: HashMap<String, u32>,
}

/// Why a program cannot be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The program breaks a rule of the MIR or a limit of the machine.
    Invalid(String),
    /// The variables, or the canvas and what else a program keeps, do not fit in the 64 KiB
    /// of work RAM.
    OutOfRam,
    /// Code and data exceed 4 MiB; the size in bytes.
    RomTooLarge(usize),
    /// The save memory of a cartridge is behind its first 2 MiB; the size in bytes.
    NoRoomToSave(usize),
    /// The generated assembly is wrong: a bug in this crate.
    Asm(asm::AsmError),
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildError::Invalid(what) => f.write_str(what),
            BuildError::OutOfRam => {
                f.write_str("the variables, the canvas and the letters do not fit in work RAM")
            }
            BuildError::RomTooLarge(bytes) => write!(f, "{bytes} bytes exceed the 4 MiB cartridge"),
            BuildError::NoRoomToSave(bytes) => write!(
                f,
                "{bytes} bytes are too many for a game that saves: its cartridge has room for 2 MiB"
            ),
            BuildError::Asm(error) => write!(f, "internal assembler error: {error}"),
        }
    }
}

impl std::error::Error for BuildError {}

/// Builds the ROM of a program lowered for [`rivet_mir::Target::MegaDrive`].
///
/// # Errors
///
/// See [`BuildError`].
pub fn build(program: &Program) -> Result<Rom, BuildError> {
    rom::build(program)
}
