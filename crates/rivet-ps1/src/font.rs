//! The letters as one picture, in which the runtime finds them.

use rivet_mir::assets::{Glyphs, LETTERS};

use crate::vram::{Picture, Place};

/// Letters in a row, as `runtime/letters.s` looks for them.
const COLUMNS: usize = 16;
/// The pixels of a letter's side.
const SIDE: usize = 8;

/// The letters side by side.
pub struct Sheet {
    pixels: Vec<u8>,
    palette: Vec<u16>,
}

impl Sheet {
    /// That of a program.
    pub fn new(glyphs: &Glyphs) -> Sheet {
        let (letters, _) = glyphs.pictures.as_chunks::<{ SIDE * SIDE / 2 }>();
        let width = COLUMNS * SIDE;
        let mut pixels = vec![0; LETTERS * SIDE * SIDE];
        for (number, letter) in letters.iter().enumerate().take(LETTERS) {
            let start = number / COLUMNS * SIDE * width + number % COLUMNS * SIDE;
            for at in 0..SIDE * SIDE {
                let pixel = letter[at / 2] >> (at % 2 * 4) & 15;
                pixels[start + at / SIDE * width + at % SIDE] = pixel;
            }
        }
        Sheet {
            pixels,
            palette: colors(&glyphs.palette),
        }
    }

    /// The picture for video memory.
    pub fn picture(&self) -> Picture<'_> {
        Picture {
            width: (COLUMNS * SIDE) as u16,
            height: (LETTERS / COLUMNS * SIDE) as u16,
            pixels: &self.pixels,
            palette: &self.palette,
        }
    }
}

/// What the runtime has to know of the place of the letters, as its assembler reads it.
/// They are at the beginning of a page.
pub fn constants(place: Place) -> String {
    let Place { page, palette, .. } = place;
    format!("FONT_PAGE = {page}\nFONT_COLORS = {palette}\n")
}

/// The colours of the letters. The console leaves out pixels whose colour is 0, so
/// that black has the highest bit, which means nothing in this use (psx-spx
/// `graphicsprocessingunitgpu.md`, "Texture Color Black Limitations"). Only the first
/// is to be left out.
pub fn colors(palette: &[u16]) -> Vec<u16> {
    let shown = |(entry, color): (usize, &u16)| match (entry, *color) {
        (1.., 0) => 0x8000,
        (_, color) => color,
    };
    palette.iter().enumerate().map(shown).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_lie_side_by_side() {
        // Each byte is two pixels with the low half of its letter's number.
        let byte = |n: usize| (n / 32 % 16 * 0x11) as u8;
        let glyphs = Glyphs {
            pictures: (0..LETTERS * 32).map(byte).collect(),
            palette: vec![0; 16],
        };
        let sheet = Sheet::new(&glyphs);
        for (at, pixel) in sheet.pixels.iter().enumerate() {
            assert_eq!(usize::from(*pixel), at % 128 / SIDE, "pixel {at}");
        }
        let picture = sheet.picture();
        assert_eq!((picture.width, picture.height), (128, 48));
    }

    #[test]
    fn black_is_seen() {
        assert_eq!(colors(&[0, 0, 0x7FFF]), [0, 0x8000, 0x7FFF]);
    }
}
