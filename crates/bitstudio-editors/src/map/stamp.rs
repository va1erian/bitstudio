//! The block of tiles the tools put down.

use rivet_assets::Map;

/// The largest tile number a map file may hold.
pub(crate) const MAX_TILE: u16 = 1023;

/// A rectangle of tile numbers ([`Map::EMPTY`] allowed), repeated as a pattern
/// by the tools.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    width: u16,
    height: u16,
    tiles: Vec<u16>,
}

impl Stamp {
    /// A stamp of one tile.
    pub fn single(tile: u16) -> Stamp {
        Stamp {
            width: 1,
            height: 1,
            tiles: vec![writable(tile)],
        }
    }

    /// A `width` x `height` stamp, row by row; `None` unless the sides are not
    /// zero and there is one tile per cell. A number a map file cannot hold
    /// becomes [`Map::EMPTY`].
    pub fn new(width: u16, height: u16, tiles: Vec<u16>) -> Option<Stamp> {
        let cells = usize::from(width) * usize::from(height);
        (cells > 0 && tiles.len() == cells).then(|| Stamp {
            width,
            height,
            tiles: tiles.into_iter().map(writable).collect(),
        })
    }

    /// Width in cells.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Height in cells.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// The tile `dx`, `dy` cells from the pattern's origin, in any direction.
    pub fn tile(&self, dx: i32, dy: i32) -> u16 {
        let x = dx.rem_euclid(i32::from(self.width));
        let y = dy.rem_euclid(i32::from(self.height));
        let index = y * i32::from(self.width) + x;
        usize::try_from(index)
            .ok()
            .and_then(|index| self.tiles.get(index))
            .copied()
            .unwrap_or(Map::EMPTY)
    }
}

fn writable(tile: u16) -> u16 {
    if tile <= MAX_TILE { tile } else { Map::EMPTY }
}
