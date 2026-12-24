//! Tiles of the picture laid out on a sheet of their own, to see how they fit
//! together: the pure half of the tile layout preview.
//!
//! A cell refers to a place in the picture, not to its pixels, so the layout
//! follows the picture as it is drawn. It is a preview only: nothing of it is
//! saved or undone.

use super::rect::Rect;

/// The side of a tile in picture pixels: the consoles draw backgrounds from
/// 8x8 patterns, and `rivet-assets` cuts tile sheets into the same squares.
pub const TILE: i32 = 8;

/// How many tiles a layout is wide.
pub const COLUMNS: i32 = 40;
/// How many tiles a layout is high: with [`COLUMNS`], 320 x 256 pixels.
pub const ROWS: i32 = 32;

/// A position counted in tiles, of the picture or of the layout.
pub type Place = (i32, i32);

/// A rectangle of the picture's tiles, at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

impl Block {
    /// The tiles `rect` (picture pixels) touches; an empty one touches the
    /// tile its corner is in.
    pub fn around(rect: Rect) -> Block {
        let (left, top) = (rect.x0.div_euclid(TILE), rect.y0.div_euclid(TILE));
        let last = |start: i32, end: i32| (end - 1).max(start).div_euclid(TILE);
        Block {
            left,
            top,
            width: last(rect.x0, rect.x1) - left + 1,
            height: last(rect.y0, rect.y1) - top + 1,
        }
    }

    /// The width and height in tiles.
    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// The tile `x`, `y` from the block's corner, starting over past its end.
    fn wrapped(&self, x: i32, y: i32) -> Place {
        (
            self.left + x.rem_euclid(self.width),
            self.top + y.rem_euclid(self.height),
        )
    }
}

/// Which tile of the picture each cell of the layout shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrangement {
    cells: Vec<Option<Place>>,
}

impl Default for Arrangement {
    fn default() -> Arrangement {
        Arrangement {
            cells: vec![None; (COLUMNS * ROWS) as usize],
        }
    }
}

impl Arrangement {
    fn index((x, y): Place) -> Option<usize> {
        let inside = (0..COLUMNS).contains(&x) && (0..ROWS).contains(&y);
        inside.then_some((y * COLUMNS + x) as usize)
    }

    /// The tile shown at `at`, if there is one.
    pub fn get(&self, at: Place) -> Option<Place> {
        Arrangement::index(at).and_then(|index| self.cells[index])
    }

    fn set(&mut self, at: Place, tile: Option<Place>) {
        if let Some(index) = Arrangement::index(at) {
            self.cells[index] = tile;
        }
    }

    /// Covers the whole layout with `block`, over and over.
    pub fn repeat(&mut self, block: Block) {
        for y in 0..ROWS {
            for x in 0..COLUMNS {
                self.set((x, y), Some(block.wrapped(x, y)));
            }
        }
    }

    /// Puts `block` down with its corner at `at`; what hangs over the edge is
    /// left out.
    pub fn stamp(&mut self, at: Place, block: Block) {
        for y in 0..block.height.min(ROWS) {
            for x in 0..block.width.min(COLUMNS) {
                self.set((at.0 + x, at.1 + y), Some(block.wrapped(x, y)));
            }
        }
    }

    /// Empties the cell at `at`.
    pub fn erase(&mut self, at: Place) {
        self.set(at, None);
    }

    /// Empties every cell.
    pub fn clear(&mut self) {
        self.cells.fill(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_the_tiles_a_rectangle_touches() {
        assert_eq!(Block::around(Rect::new(0, 0, 8, 16)).size(), (1, 2));
        let block = Block::around(Rect::new(7, 9, 2, 1));
        assert_eq!(block.size(), (2, 1), "it reaches into the next tile");
        assert_eq!(block.wrapped(0, 0), (0, 1));
        assert_eq!(Block::around(Rect::new(20, 4, 0, 0)).size(), (1, 1));
    }

    #[test]
    fn repeating_starts_over_past_the_block() {
        let mut layout = Arrangement::default();
        layout.repeat(Block::around(Rect::new(8, 0, 16, 8)));
        assert_eq!(layout.get((0, 0)), Some((1, 0)));
        assert_eq!(layout.get((1, 5)), Some((2, 0)));
        assert_eq!(layout.get((2, 5)), Some((1, 0)));
        assert!(layout.get((COLUMNS - 1, ROWS - 1)).is_some());
        layout.clear();
        assert_eq!(layout, Arrangement::default());
    }

    #[test]
    fn a_stamp_is_clipped_to_the_layout() {
        let mut layout = Arrangement::default();
        let block = Block::around(Rect::new(0, 0, 24, 24));
        layout.stamp((COLUMNS - 1, -1), block);
        assert_eq!(layout.get((COLUMNS - 1, 0)), Some((0, 1)));
        assert_eq!(layout.get((COLUMNS, 0)), None);
        assert_eq!(layout.get((0, 0)), None, "nothing wraps to the next row");
        layout.erase((COLUMNS - 1, 0));
        layout.erase((500, 500));
        assert_eq!(layout.get((COLUMNS - 1, 0)), None);
    }
}
