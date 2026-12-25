//! A map of the picture's tiles, to see how they fit together while they are
//! being drawn: the pure half of the map preview.
//!
//! A cell refers to a place in the picture, not to its pixels, so the map
//! follows the picture as it changes. It is a preview only: nothing of it is
//! saved or undone.

use super::bitmap::Bitmap;
use super::rect::Rect;

/// The side of a tile in picture pixels: the consoles draw backgrounds from
/// 8x8 patterns, and `rivet-assets` cuts tile sheets into the same squares.
pub const TILE: i32 = 8;

/// How many tiles a map is wide: a playfield has 64x32 cells (The HAL in
/// `docs/architecture.md`).
const COLUMNS: i32 = 64;
/// How many tiles a map is high.
const ROWS: i32 = 32;

/// The size of a map's picture in pixels.
pub const MAP_SIZE: (u32, u32) = ((COLUMNS * TILE) as u32, (ROWS * TILE) as u32);

/// A position counted in tiles, of the picture or of the map.
pub type Place = (i32, i32);

/// The places from `from` to `to`, both included, without a gap: a fast drag
/// skips cells between two pointer events.
pub fn places_between(from: Place, to: Place) -> impl Iterator<Item = Place> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let steps = dx.abs().max(dy.abs());
    let along = move |start: i32, by: i32, step: i32| {
        start + (f64::from(by) * f64::from(step) / f64::from(steps.max(1))).round() as i32
    };
    (0..=steps).map(move |step| (along(from.0, dx, step), along(from.1, dy, step)))
}

/// A rectangle of the picture's tiles, at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

impl Default for Block {
    /// The picture's first tile.
    fn default() -> Block {
        Block {
            left: 0,
            top: 0,
            width: 1,
            height: 1,
        }
    }
}

impl Block {
    /// The tiles with `a` and `b` in opposite corners, kept inside a picture
    /// of `size` pixels.
    pub fn between(a: Place, b: Place, size: (u32, u32)) -> Block {
        // A tile the picture's edge cuts through is one too.
        let last = |pixels: u32| (pixels.div_ceil(TILE as u32) as i32 - 1).max(0);
        let (right, bottom) = (last(size.0), last(size.1));
        let (ax, bx) = (a.0.clamp(0, right), b.0.clamp(0, right));
        let (ay, by) = (a.1.clamp(0, bottom), b.1.clamp(0, bottom));
        Block {
            left: ax.min(bx),
            top: ay.min(by),
            width: (ax - bx).abs() + 1,
            height: (ay - by).abs() + 1,
        }
    }

    /// The block as far as a picture of `size` pixels has it.
    pub fn within(self, size: (u32, u32)) -> Block {
        let end = (self.left + self.width - 1, self.top + self.height - 1);
        Block::between((self.left, self.top), end, size)
    }

    /// The block's top left tile.
    pub fn corner(&self) -> Place {
        (self.left, self.top)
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

/// Which tile of the picture each cell of the map shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileMap {
    cells: Vec<Option<Place>>,
}

impl Default for TileMap {
    fn default() -> TileMap {
        TileMap {
            cells: vec![None; (COLUMNS * ROWS) as usize],
        }
    }
}

impl TileMap {
    fn set(&mut self, (x, y): Place, tile: Option<Place>) {
        if (0..COLUMNS).contains(&x) && (0..ROWS).contains(&y) {
            self.cells[(y * COLUMNS + x) as usize] = tile;
        }
    }

    /// Covers the whole map with `block`, over and over.
    pub fn fill(&mut self, block: Block) {
        for y in 0..ROWS {
            for x in 0..COLUMNS {
                self.set((x, y), Some(block.wrapped(x, y)));
            }
        }
    }

    /// Puts `block` down with its corner at `at`; what hangs over the edge is
    /// left out.
    pub fn stamp(&mut self, at: Place, block: Block) {
        // Only the map's own cells: a block can be as large as a picture.
        for y in at.1.max(0)..(at.1 + block.height).min(ROWS) {
            for x in at.0.max(0)..(at.0 + block.width).min(COLUMNS) {
                self.set((x, y), Some(block.wrapped(x - at.0, y - at.1)));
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

    /// The map drawn with the tiles `picture` has now, [`MAP_SIZE`] large and
    /// transparent where a cell is empty or its tile is no longer there.
    pub fn draw(&self, picture: &Bitmap) -> Bitmap {
        let mut drawn = Bitmap::transparent(MAP_SIZE.0, MAP_SIZE.1);
        for (index, cell) in self.cells.iter().enumerate() {
            if let Some((x, y)) = cell {
                let tile = Rect::new(x * TILE, y * TILE, TILE as u32, TILE as u32);
                let at = (index as i32 % COLUMNS, index as i32 / COLUMNS);
                drawn.blit(at.0 * TILE, at.1 * TILE, picture, tile);
            }
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: (u32, u32) = (32, 20);

    /// The tile the map has at `at`.
    fn tile(map: &TileMap, (x, y): Place) -> Option<Place> {
        map.cells[(y * COLUMNS + x) as usize]
    }

    #[test]
    fn a_block_has_both_corners_and_stays_in_the_picture() {
        let block = Block::between((2, 1), (1, 0), PICTURE);
        assert_eq!((block.corner(), block.size()), ((1, 0), (2, 2)));
        let block = Block::between((-5, 1), (50, 50), PICTURE);
        assert_eq!((block.corner(), block.size()), ((0, 1), (4, 2)));
    }

    #[test]
    fn a_block_follows_a_picture_that_shrinks() {
        let block = Block::between((1, 0), (3, 2), PICTURE);
        assert_eq!(block.within(PICTURE), block);
        let less = block.within((16, 8));
        assert_eq!((less.corner(), less.size()), ((1, 0), (1, 1)));
        assert_eq!(block.within((1, 1)), Block::default());
    }

    #[test]
    fn filling_starts_over_past_the_block() {
        let mut map = TileMap::default();
        map.fill(Block::between((1, 0), (2, 0), PICTURE));
        assert_eq!(tile(&map, (0, 0)), Some((1, 0)));
        assert_eq!(tile(&map, (1, 5)), Some((2, 0)));
        assert_eq!(tile(&map, (2, 5)), Some((1, 0)));
        assert!(tile(&map, (COLUMNS - 1, ROWS - 1)).is_some());
        map.clear();
        assert_eq!(map, TileMap::default());
    }

    #[test]
    fn a_stamp_is_clipped_to_the_map() {
        let mut map = TileMap::default();
        map.stamp((COLUMNS - 1, -1), Block::between((0, 0), (2, 2), PICTURE));
        assert_eq!(tile(&map, (COLUMNS - 1, 0)), Some((0, 1)));
        assert_eq!(tile(&map, (0, 0)), None, "nothing wraps to the next row");
        map.erase((COLUMNS - 1, 0));
        map.erase((500, 500));
        assert_eq!(tile(&map, (COLUMNS - 1, 0)), None);
    }

    #[test]
    fn a_drag_leaves_no_gap() {
        let places: Vec<Place> = places_between((3, 1), (0, 2)).collect();
        assert_eq!(places.first(), Some(&(3, 1)));
        assert_eq!(places.last(), Some(&(0, 2)));
        assert_eq!(places.len(), 4);
        assert_eq!(places_between((5, 5), (5, 5)).count(), 1);
    }

    #[test]
    fn a_map_is_drawn_with_the_picture_as_it_is_now() {
        let red = [255, 0, 0, 255];
        let mut picture = Bitmap::white(16, 8);
        let mut map = TileMap::default();
        map.stamp((1, 0), Block::between((1, 0), (1, 0), (16, 8)));
        // A place the picture had before it shrank.
        map.stamp((2, 0), Block::between((3, 0), (3, 0), PICTURE));
        picture.put(9, 1, red);
        let drawn = map.draw(&picture);
        assert_eq!(drawn.size(), MAP_SIZE);
        assert_eq!(drawn.get(9, 1), Some(red));
        assert_eq!(drawn.get(10, 1), Some([255; 4]));
        assert_eq!(drawn.get(0, 0).map(|p| p[3]), Some(0), "an empty cell");
        assert_eq!(drawn.get(16, 0).map(|p| p[3]), Some(0), "a lost tile");
    }
}
