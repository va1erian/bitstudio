//! What a figure looks like while it moves: no widgets, no windows.

mod floor;
mod model;
mod orbit;
mod player;
#[cfg(test)]
mod tests;

pub use floor::floor;
pub use model::{Joint, Model};
pub use orbit::Orbit;
pub use player::{Player, length};
