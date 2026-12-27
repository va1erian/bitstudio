//! What 3D projects are given.

use rivet_mir::Target;
use rivet_mir::assets::{Glyphs, LETTERS};

use crate::sheet::{Indexed, PALETTE_COLORS};
use crate::{AssetError, Picture};

/// The letters of `font`, which has at least 96 tiles, for a machine of 3D projects.
///
/// # Errors
///
/// When it has more colours than a palette.
pub fn glyphs(font: &Picture, target: Target) -> Result<Glyphs, AssetError> {
    let sheet = Indexed::new("the font", font, target, PALETTE_COLORS)?;
    let columns = sheet.width / 8;
    let pictures = (0..LETTERS).flat_map(|letter| {
        let pixels = sheet.region(letter % columns * 8, letter / columns * 8, 8, 8);
        let (pairs, _) = pixels.as_chunks::<2>();
        let bytes: Vec<u8> = pairs
            .iter()
            .map(|[left, right]| right << 4 | left)
            .collect();
        bytes
    });
    let mut palette = vec![0];
    palette.extend(&sheet.colors);
    palette.resize(PALETTE_COLORS + 1, 0);
    Ok(Glyphs {
        pictures: pictures.collect(),
        palette,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_keeps_its_pixels_and_colours() {
        let font = crate::font();
        let glyphs = glyphs(&font, Target::Ps1).expect("two colours");
        assert_eq!(glyphs.pictures.len(), LETTERS * 32);
        assert_eq!(glyphs.palette.len(), 16);
        let letter = usize::from(b'R' - b' ');
        for (at, byte) in glyphs.pictures[letter * 32..][..32].iter().enumerate() {
            for (side, entry) in [byte & 15, byte >> 4].into_iter().enumerate() {
                let (x, y) = (
                    letter % 16 * 8 + at % 4 * 2 + side,
                    letter / 16 * 8 + at / 4,
                );
                let [r, g, b, a] = font.pixels[y * font.width as usize + x];
                assert_eq!(entry == 0, a < 128, "at {x}, {y}");
                if entry != 0 {
                    let color = glyphs.palette[usize::from(entry)];
                    assert_eq!(color, Target::Ps1.color([r, g, b]));
                }
            }
        }
    }

    #[test]
    fn a_font_of_many_colours_is_refused() {
        let mut font = crate::font();
        for (at, pixel) in font.pixels.iter_mut().take(40).enumerate() {
            *pixel = [at as u8 * 6, 0, 0, 255];
        }
        let problem = glyphs(&font, Target::Pc3d)
            .expect_err("too many")
            .to_string();
        assert!(problem.contains("the font uses"), "{problem}");
    }
}
