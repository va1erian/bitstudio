//! A picture cut into the tiles a map numbers.

use rivet_assets::Picture;

/// The side of a tile in pixels.
pub const TILE: u32 = 8;

/// The tiles of a picture, numbered row by row.
#[derive(Clone, Debug)]
pub struct TileSet {
    picture: Picture,
}

impl TileSet {
    /// Cuts `picture` into tiles; `None` when it is smaller than one tile.
    /// Pixels beyond the last whole tile are ignored.
    pub fn new(picture: Picture) -> Option<TileSet> {
        (picture.width >= TILE && picture.height >= TILE).then_some(TileSet { picture })
    }

    /// Tiles in a row.
    pub fn columns(&self) -> u32 {
        self.picture.width / TILE
    }

    /// Rows of tiles.
    pub fn rows(&self) -> u32 {
        self.picture.height / TILE
    }

    /// How many tiles there are.
    pub fn len(&self) -> u32 {
        self.columns() * self.rows()
    }

    /// A tile set always has a tile.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The pixel at `x`, `y` (0..8) of `tile`, or `None` if there is no such
    /// tile.
    pub fn pixel(&self, tile: u32, x: u32, y: u32) -> Option<[u8; 4]> {
        if tile >= self.len() || x >= TILE || y >= TILE {
            return None;
        }
        let left = (tile % self.columns()) * TILE;
        let top = (tile / self.columns()) * TILE;
        let index = (top + y) * self.picture.width + left + x;
        self.picture.pixels.get(index as usize).copied()
    }
}
