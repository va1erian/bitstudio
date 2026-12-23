//! The letters of a font at their own widths.

use rivet_mir::assets::LETTERS;

use crate::Picture;

/// The width of a character without ink, such as the space.
const SPACE: u8 = 4;

/// The part of a font's tile that a letter takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Extent {
    /// The first column with ink.
    left: usize,
    /// Its columns of ink and a gap of one, at most the 8 of its tile.
    pub width: u8,
}

/// The widths in pixels of a font's letters, with the gap that follows each.
/// The font has at least 96 tiles.
pub fn letter_widths(font: &Picture) -> Vec<u8> {
    extents(font).iter().map(|e| e.width).collect()
}

/// What each letter takes of its tile. Ink is every colour but the paper, which
/// is the colour of the space, and the shadow. A shadow falls into the gap
/// behind a letter: it is the darkest colour of a font that has several.
pub(crate) fn extents(font: &Picture) -> Vec<Extent> {
    let paper = shade(font.pixels[0]);
    let letters: Vec<[Option<[u8; 3]>; 64]> = (0..LETTERS).map(|i| tile(font, i)).collect();
    let marks = letters.iter().flatten().filter(|p| **p != paper);
    let darkest = marks.clone().min_by_key(|p| brightness(**p)).copied();
    let shadow = darkest.filter(|dark| marks.clone().any(|p| p != dark));
    letters
        .iter()
        .map(|pixels| {
            let ink = |x: &usize| {
                (0..8).any(|y| {
                    let pixel = pixels[y * 8 + x];
                    pixel != paper && Some(pixel) != shadow
                })
            };
            match ((0..8).find(ink), (0..8).rfind(ink)) {
                (Some(left), Some(right)) => Extent {
                    left,
                    width: (right - left + 2).min(8) as u8,
                },
                _ => Extent {
                    left: 0,
                    width: SPACE,
                },
            }
        })
        .collect()
}

/// The colour numbers of a letter's tile with the letter at the left edge and
/// `paper` behind it.
pub(crate) fn picture(pixels: &[u8; 64], extent: Extent, paper: u8) -> [u8; 64] {
    std::array::from_fn(|i| {
        let from = i % 8 + extent.left;
        if i % 8 < usize::from(extent.width) && from < 8 {
            pixels[i / 8 * 8 + from]
        } else {
            paper
        }
    })
}

/// A pixel's colour; `None` if it is transparent.
fn shade([r, g, b, a]: [u8; 4]) -> Option<[u8; 3]> {
    (a >= 128).then_some([r, g, b])
}

fn brightness(shade: Option<[u8; 3]>) -> u16 {
    shade.map_or(0, |parts| parts.into_iter().map(u16::from).sum())
}

fn tile(font: &Picture, index: usize) -> [Option<[u8; 3]>; 64] {
    let width = font.width as usize;
    let columns = width / 8;
    let (left, top) = (index % columns * 8, index / columns * 8);
    std::array::from_fn(|i| shade(font.pixels[(top + i / 8) * width + left + i % 8]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width(widths: &[u8], letter: u8) -> u8 {
        widths[usize::from(letter - b' ')]
    }

    #[test]
    fn letters_are_as_wide_as_their_ink_and_a_gap() {
        // The shadow of the built-in font falls into the gap.
        let widths = letter_widths(&crate::font());
        assert_eq!(widths.len(), LETTERS);
        assert_eq!(width(&widths, b' '), SPACE);
        assert_eq!(width(&widths, b'!'), 3);
        assert_eq!(width(&widths, b'A'), 7);
        assert_eq!(width(&widths, b'M'), 8);
    }

    #[test]
    fn a_font_of_one_colour_has_no_shadow() {
        let mut font = crate::font();
        for pixel in &mut font.pixels {
            *pixel = if pixel[0] == 255 { *pixel } else { [0; 4] };
        }
        assert_eq!(letter_widths(&font), letter_widths(&crate::font()));
    }

    #[test]
    fn pictures_begin_at_the_left_edge() {
        let pixels = std::array::from_fn(|i| (i % 8) as u8);
        let extent = Extent { left: 2, width: 3 };
        let row = &picture(&pixels, extent, 9)[..8];
        assert_eq!(row, [2, 3, 4, 9, 9, 9, 9, 9]);
    }
}
