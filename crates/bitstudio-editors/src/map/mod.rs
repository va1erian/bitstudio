//! The map editor's model: no widgets, no windows.

mod camera;
mod document;
mod editor;
mod placing;
mod stamp;
mod tileset;
mod tools;

pub use camera::{Camera, MAX_ZOOM};
pub use document::Document;
pub use editor::{Editor, PointerButton, Tool};
pub use placing::{Area, Placing, Spot, is_there};
pub use stamp::Stamp;
pub use tileset::TileSet;

#[cfg(test)]
mod tests;

/// A cell position, which may lie outside the map.
pub type Cell = (i32, i32);
