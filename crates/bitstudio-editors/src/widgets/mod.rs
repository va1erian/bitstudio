//! What the editors of maps and levels share of their windows.

mod part;
mod surface;

pub(crate) use part::{Part, part};
pub use surface::Pointer;
pub(crate) use surface::{Surface, capture};
