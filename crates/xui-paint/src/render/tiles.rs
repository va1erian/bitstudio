//! Drawing a tile layout: the picture's tiles, each where the layout has it.

use super::over_checker;
use crate::model::{Arrangement, Bitmap, COLUMNS, ROWS, TILE};

/// A drawn layout: RGBA8, row-major, see-through where a cell is empty.
#[derive(Debug, PartialEq, Eq)]
pub struct Tiles {
    /// Width in view pixels.
    pub width: u32,
    /// Height in view pixels.
    pub height: u32,
    /// `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

/// Draws the part of `layout` that fits in a `view`-sized node from its top
/// left corner, `zoom` view pixels to a pixel of `flat`. `None` when the view
/// is empty.
pub fn render_tiles(
    flat: &Bitmap,
    layout: &Arrangement,
    zoom: i32,
    view: (i32, i32),
) -> Option<Tiles> {
    let zoom = zoom.max(1);
    let width = view.0.min(COLUMNS * TILE * zoom);
    let height = view.1.min(ROWS * TILE * zoom);
    if width <= 0 || height <= 0 {
        return None;
    }
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    let (pixels, _) = rgba.as_chunks_mut::<4>();
    for (index, out) in pixels.iter_mut().enumerate() {
        let at = (index as i32 % width / zoom, index as i32 / width / zoom);
        let Some(tile) = layout.get((at.0 / TILE, at.1 / TILE)) else {
            continue;
        };
        let inside = (at.0 % TILE, at.1 % TILE);
        // A tile that is no longer in the picture is as empty as a cell.
        if let Some(pixel) = flat.get(tile.0 * TILE + inside.0, tile.1 * TILE + inside.1) {
            let light = (at.0 * 2 / TILE + at.1 * 2 / TILE) % 2 == 0;
            *out = over_checker(pixel, light);
        }
    }
    Some(Tiles {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, Rect};

    #[test]
    fn a_layout_shows_the_picture_as_it_is_now() {
        let red = [255, 0, 0, 255];
        let mut flat = Bitmap::white(16, 8);
        let mut layout = Arrangement::default();
        layout.stamp((1, 0), Block::around(Rect::new(8, 0, 8, 8)));
        layout.stamp((2, 0), Block::around(Rect::new(80, 0, 8, 8)));
        flat.put(9, 1, red);
        let drawn = render_tiles(&flat, &layout, 2, (100, 20)).unwrap();
        assert_eq!((drawn.width, drawn.height), (100, 20));
        let at = |x: usize, y: usize| &drawn.rgba[(y * 100 + x) * 4..][..4];
        assert_eq!(at(16 + 2, 2), red, "the second tile's own pixel");
        assert_eq!(at(16 + 3, 3), red, "two view pixels to a pixel");
        assert_eq!(at(16 + 4, 2), [255; 4]);
        assert_eq!(at(0, 0), [0; 4], "an empty cell");
        assert_eq!(at(33, 0), [0; 4], "a tile outside the picture");
    }

    #[test]
    fn an_empty_view_draws_nothing() {
        let flat = Bitmap::white(8, 8);
        assert!(render_tiles(&flat, &Arrangement::default(), 1, (0, 10)).is_none());
    }
}
