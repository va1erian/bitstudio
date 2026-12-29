//! What the editors of maps and levels share of their windows.

mod part;
mod screen;
mod spec_fields;
mod surface;

pub(crate) use part::{Part, part};
pub(crate) use screen::{Over, Screen, image};
pub(crate) use spec_fields::{SpecFields, life, set_value};
pub use surface::Pointer;
pub(crate) use surface::{Surface, capture};
