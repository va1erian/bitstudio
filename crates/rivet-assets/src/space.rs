//! What 3D projects are given.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::assets::{Glyphs, LETTERS};
use rivet_mir::space::{MAX_SIDE, Texture};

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

/// The most colours of a texture, one of which may be that nothing is there.
const TEXTURE_COLORS: usize = 256;

/// Black that is seen, on a texture.
const BLACK: u16 = 0x8000;

/// The texture in a PNG file. All machines of 3D projects have the same colours.
///
/// # Errors
///
/// When it is no picture, or a too large or too colourful one.
pub fn texture(png: &[u8]) -> Result<Texture, AssetError> {
    let picture = Picture::decode_png(png)?;
    let side = |side: u32| u16::try_from(side).ok().filter(|side| *side <= MAX_SIDE);
    let (Some(width), Some(height)) = (side(picture.width), side(picture.height)) else {
        return Err(AssetError::new(format!(
            "a texture is at most {MAX_SIDE}x{MAX_SIDE}; this is {}x{}",
            picture.width, picture.height
        )));
    };
    let is_hole = |alpha: u8| alpha < 128;
    let mut palette = Vec::new();
    let mut entries = HashMap::new();
    // What is not there is the first entry if it is any.
    if picture.pixels.iter().any(|[.., a]| is_hole(*a)) {
        palette.push(0);
        entries.insert(0, 0);
    }
    let mut pixels = Vec::with_capacity(picture.pixels.len());
    for &[r, g, b, a] in &picture.pixels {
        let color = match Target::Ps1.color([r, g, b]) {
            _ if is_hole(a) => 0,
            0 => BLACK,
            color => color,
        };
        let next = entries.len();
        let entry = *entries.entry(color).or_insert(next);
        if entry == next {
            palette.push(color);
        }
        // Cut off beyond the limit, which is reported below.
        pixels.push(entry as u8);
    }
    if palette.len() > TEXTURE_COLORS {
        let count = palette.len();
        return Err(AssetError::new(format!(
            "a texture has at most {TEXTURE_COLORS} colours; this has {count}"
        )));
    }
    let few = palette.len() <= PALETTE_COLORS + 1;
    palette.resize(
        if few {
            PALETTE_COLORS + 1
        } else {
            TEXTURE_COLORS
        },
        0,
    );
    Ok(Texture {
        width,
        height,
        palette,
        pixels,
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

    fn made(
        width: u32,
        height: u32,
        color: impl Fn(u32) -> [u8; 4],
    ) -> Result<Texture, AssetError> {
        let picture = Picture {
            width,
            height,
            pixels: (0..width * height).map(color).collect(),
        };
        texture(&picture.encode_png().expect("a picture"))
    }

    #[test]
    fn a_texture_has_16_or_256_colours() {
        let level = |n: u32| (n * 255 / 31) as u8;
        let gray = |n: u32| [level(n / 32), 0, level(n % 32), 255];
        for (count, wanted) in [(1, 16), (16, 16), (17, 256), (256, 256)] {
            let texture = made(count, 1, gray).expect("few enough");
            assert_eq!(texture.palette.len(), wanted, "{count}");
            assert!(texture.is_valid());
            for (n, entry) in (0..count).zip(&texture.pixels) {
                let [r, g, b, _] = gray(n);
                let color = Target::Ps1.color([r, g, b]);
                let found = texture.palette[usize::from(*entry)];
                assert_eq!(found, if color == 0 { BLACK } else { color });
            }
        }
        let problem = made(257, 1, gray).expect_err("too wide");
        assert!(problem.to_string().contains("this is 257x1"), "{problem}");
        let problem = made(16, 17, gray).expect_err("too many");
        assert!(problem.to_string().contains("this has 272"), "{problem}");
    }

    #[test]
    fn a_hole_is_no_colour() {
        let texture = made(3, 1, |n| [0, 0, 0, if n == 1 { 0 } else { 255 }]).expect("few enough");
        let shown = texture
            .pixels
            .iter()
            .map(|e| texture.palette[usize::from(*e)]);
        assert_eq!(shown.collect::<Vec<_>>(), [BLACK, 0, BLACK]);
    }
}
