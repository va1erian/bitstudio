//! The PC backend of Rivet.
//!
//! [`build`] compiles MIR to a register bytecode held in an [`Image`] (a
//! `.rvx` file), and [`PcMachine`] runs an image as a
//! [`rivet_machine::Machine`] with a software picture and synthesiser.

mod audio;
pub mod bundle;
mod canvas;
mod compile;
pub mod debug;
mod image;
mod machine;
mod math;
mod op;
mod space;
mod video;
mod vm;

pub use compile::{BuildError, build};
pub use image::{Image, ImageError};
pub use machine::{DEFAULT_BUDGET, PcMachine};
