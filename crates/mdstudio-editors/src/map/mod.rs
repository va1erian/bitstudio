//! The map editor's model: no widgets, no windows.

mod camera;
mod document;
mod editor;
mod stamp;
mod tileset;
mod tools;

pub use camera::{Camera, MAX_ZOOM};
pub use document::Document;
pub use editor::{Editor, PointerButton, Tool};
pub use stamp::Stamp;
pub use tileset::{TILE, TileSet};

#[cfg(test)]
mod tests;

/// A cell position, which may lie outside the map.
pub type Cell = (i32, i32);
