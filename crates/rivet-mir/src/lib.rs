//! The mid-level IR (MIR) between the Rivet front end and its backends.
//!
//! The front end lowers everything language-level (entities, queries, events,
//! playfields, music) to plain scalars, static arrays and structured control
//! flow. A backend only has to translate this module's few node kinds and to
//! implement the [`HalOp`] operations. `docs/architecture.md` specifies both;
//! [`interp`] is the executable definition of the arithmetic.

pub mod assets;
pub mod census;
mod check;
pub mod debug;
pub mod footprint;
mod hal;
pub mod instruments;
pub mod interp;
pub mod liveness;
mod loops;
pub mod pack;
mod print;
mod program;
pub mod score;
pub mod space;
mod target;
pub mod testing;

pub use hal::HalOp;
pub use loops::is_outer_half;
pub use program::*;
pub use target::{CARD_BYTES, Kind, PC_LETTER_CELLS, SAVE_BYTES, Target};
