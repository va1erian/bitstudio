//! Imports a program's graphics and converts them for a [`Target`](rivet_mir::Target).
//!
//! [`Picture`] reads PNG files, [`Map`] reads playfield maps, and [`Packer`]
//! turns tile sheets and sprite sheets into the native
//! [`Assets`](rivet_mir::assets::Assets) a backend loads into video memory.
//! [`font`] is the built-in character set, and [`Survey`] tells an editor what a
//! machine makes of a picture's colours.

mod encode;
mod error;
mod font;
mod glyphs;
mod groups;
mod letters;
mod map;
mod packer;
mod palette;
mod picture;
mod sheet;
mod space;
mod sprite;
mod stage_set;
mod still;
mod survey;

pub use error::AssetError;
pub use font::font;
pub use letters::{letter_lefts, letter_tails, letter_widths};
pub use map::{
    Life, MAX_MAP_HEIGHT, MAX_MAP_WIDTH, MAX_MARGIN, MAX_PLACE, MAX_THINGS, Map, MapNotes, Thing,
    ThingSpec, words,
};
pub use packer::{Packed, Packer, SpriteId, TileSet, TileSetId};
pub use picture::Picture;
pub use space::{glyphs, texture};
pub use survey::{ShownColor, Survey};
