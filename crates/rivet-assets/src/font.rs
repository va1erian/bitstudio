//! The built-in font as an ordinary tile sheet.

use crate::Picture;
use crate::glyphs::GLYPHS;

const INK: [u8; 4] = [255, 255, 255, 255];
const SHADOW: [u8; 4] = [32, 32, 64, 255];
const COLUMNS: usize = 16;

/// The built-in 8x8 font as a 16x6 sheet: ASCII 32..=127, white with a dark
/// one-pixel drop shadow, transparent background. Character `c` is tile
/// `c - 32`.
pub fn font() -> Picture {
    let width = COLUMNS * 8;
    let height = GLYPHS.len() / COLUMNS * 8;
    let mut pixels = vec![[0; 4]; width * height];
    // The shadow goes down first so that the ink covers it.
    for (offset, color) in [(1, SHADOW), (0, INK)] {
        for (i, rows) in GLYPHS.iter().enumerate() {
            let left = i % COLUMNS * 8 + offset;
            let top = i / COLUMNS * 8 + offset;
            for (y, row) in rows.iter().enumerate() {
                for x in (0..7).filter(|x| row >> (6 - x) & 1 == 1) {
                    pixels[(top + y) * width + left + x] = color;
                }
            }
        }
    }
    Picture {
        width: width as u32,
        height: height as u32,
        pixels,
    }
}
