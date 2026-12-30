//! What the editors share of their windows.

mod bar;
mod number;
mod part;
mod screen;
mod spec_fields;
mod surface;

pub(crate) use bar::first_bar;
pub(crate) use number::{Lift, Number, color, find, hex, three};
pub(crate) use part::{Part, part};
pub(crate) use screen::{Over, Screen, image};
pub(crate) use spec_fields::{SpecFields, life, set_value};
pub use surface::Pointer;
pub(crate) use surface::{Surface, capture};
