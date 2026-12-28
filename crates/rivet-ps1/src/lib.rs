//! The PlayStation backend: MIR to an executable file.
//!
//! [`build`] compiles a program with `rivet-mips` and links it with the runtime in
//! `runtime/*.s`. No tools or libraries of others are involved. The facts about the
//! console, with their sources, are in `docs/ps1-hardware.md`.
#![forbid(unsafe_code)]

mod card;
mod exe;
mod faces;
mod font;
mod mesh;
mod odd;
mod sound;
mod vram;

pub use exe::build;

use rivet_mir::footprint::Footprint;

/// A built program.
#[derive(Clone, Debug)]
pub struct Executable {
    /// The file, a PS-EXE.
    pub bytes: Vec<u8>,
    /// The instructions with their addresses.
    pub listing: String,
    /// What takes the console's memory.
    pub footprint: Footprint,
}

/// Why a program cannot be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The program breaks a rule of the MIR or a limit of the machine.
    Invalid(String),
    /// The program and its variables do not fit in the memory; how many bytes too many.
    OutOfMemory(u32),
    /// The code cannot be made.
    Code(rivet_mips::Error),
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildError::Invalid(what) => f.write_str(what),
            BuildError::OutOfMemory(bytes) => {
                write!(f, "the program is {bytes} bytes too large for the memory")
            }
            BuildError::Code(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<rivet_mips::Error> for BuildError {
    fn from(error: rivet_mips::Error) -> BuildError {
        BuildError::Code(error)
    }
}
