//! The letters of a font at their own widths.

use rivet_mir::assets::LETTERS;

use crate::Picture;

/// The width of a character without ink, such as the space.
const SPACE: u8 = 4;

/// A pixel's colour; `None` if it is transparent.
type Shade = Option<[u8; 3]>;

/// The pixels of a letter, in rows of 8: one tile, or two with its tail.
type Pixels = Vec<Shade>;

/// The part of a font's tile that a letter takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Extent {
    /// The first column with ink.
    left: usize,
    /// Its columns of ink and a gap of one, at most the 8 of its tile.
    pub width: u8,
    /// Whether something of it hangs below the line.
    pub tail: bool,
}

/// The widths in pixels of a font's letters, with the gap that follows each.
/// The font has at least 96 tiles.
pub fn letter_widths(font: &Picture) -> Vec<u8> {
    extents(font).iter().map(|e| e.width).collect()
}

/// The columns of their tiles where a font's letters begin.
/// The font has at least 96 tiles.
pub fn letter_lefts(font: &Picture) -> Vec<u8> {
    extents(font).iter().map(|e| e.left as u8).collect()
}

/// The number of the picture with the tail of each letter: what hangs below the
/// line, as with a `g`. They are numbered on from the letters; 0 is for a letter
/// without one. A font has tails in 96 more tiles, in the order of the letters.
pub fn letter_tails(font: &Picture) -> Vec<u8> {
    let mut next = LETTERS as u8;
    let number = |extent: &Extent| {
        let own = if extent.tail { next } else { 0 };
        next += u8::from(extent.tail);
        own
    };
    extents(font).iter().map(number).collect()
}

/// What each letter takes of its tile. Ink is every colour but the paper, which
/// is the colour of the space, and the shadow, which falls into the gap behind
/// a letter.
pub(crate) fn extents(font: &Picture) -> Vec<Extent> {
    let paper = shade(font.pixels[0]);
    let letters: Vec<Pixels> = (0..LETTERS).map(|i| letter(font, i)).collect();
    let shadow = shadow(&letters, paper);
    letters
        .iter()
        .map(|pixels| {
            let ink =
                |x: &usize| column(pixels, *x).any(|pixel| pixel != paper && Some(pixel) != shadow);
            let tail = pixels.iter().skip(64).any(|&pixel| pixel != paper);
            match ((0..8).find(ink), (0..8).rfind(ink)) {
                (Some(left), Some(right)) => Extent {
                    left,
                    width: (right - left + 2).min(8) as u8,
                    tail,
                },
                _ => Extent {
                    left: 0,
                    width: SPACE,
                    tail,
                },
            }
        })
        .collect()
}

/// The colour of a font's shadow, if it has one: the darkest, unless some
/// letter begins with it. Then it is an outline, or what the letters are drawn
/// in, and leaving it out would cut them.
fn shadow(letters: &[Pixels], paper: Shade) -> Option<Shade> {
    let marks = letters.iter().flatten().filter(|p| **p != paper);
    let darkest = *marks.min_by_key(|p| brightness(**p))?;
    let begins_with_it = |pixels: &Pixels| {
        let marked = |x: &usize| column(pixels, *x).any(|p| p != paper);
        let first = (0..8).find(marked);
        first.is_some_and(|x| column(pixels, x).all(|p| p == paper || p == darkest))
    };
    (!letters.iter().any(begins_with_it)).then_some(darkest)
}

fn column(pixels: &Pixels, x: usize) -> impl Iterator<Item = Shade> {
    pixels.iter().skip(x).step_by(8).copied()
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

fn shade([r, g, b, a]: [u8; 4]) -> Shade {
    (a >= 128).then_some([r, g, b])
}

fn brightness(shade: Shade) -> u16 {
    shade.map_or(0, |parts| parts.into_iter().map(u16::from).sum())
}

fn letter(font: &Picture, index: usize) -> Pixels {
    let mut pixels = tile(font, index).to_vec();
    // Of a picture with odd sides only whole tiles count.
    if (font.width / 8 * (font.height / 8)) as usize >= 2 * LETTERS {
        pixels.extend(tile(font, index + LETTERS));
    }
    pixels
}

fn tile(font: &Picture, index: usize) -> [Shade; 64] {
    let width = font.width as usize;
    let columns = width / 8;
    let (left, top) = (index % columns * 8, index / columns * 8);
    std::array::from_fn(|i| shade(font.pixels[(top + i / 8) * width + left + i % 8]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_with_odd_sides_has_no_tails_in_tiles_that_are_not_whole() {
        for (width, height) in [(15, 824), (100, 128), (129, 127)] {
            let pixels = vec![[0; 4]; (width * height) as usize];
            let font = Picture {
                width,
                height,
                pixels,
            };
            assert_eq!(letter_widths(&font), [SPACE; LETTERS], "{width}x{height}");
        }
    }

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
    fn letters_begin_at_their_ink() {
        let lefts = letter_lefts(&crate::font());
        let left = |letter: u8| width(&lefts, letter);
        assert_eq!((*b" !(A").map(left), [0, 2, 1, 0]);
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
    fn a_dark_edge_is_part_of_a_letter() {
        // An `I` of white between two black columns, as an outline draws it.
        let mut font = Picture {
            width: 128,
            height: 48,
            pixels: vec![[0, 0, 200, 255]; 128 * 48],
        };
        let at = |x: usize, y: usize| (16 + y) * 128 + 9 * 8 + x;
        for y in 0..7 {
            font.pixels[at(2, y)] = [0, 0, 0, 255];
            font.pixels[at(3, y)] = [255; 4];
            font.pixels[at(4, y)] = [0, 0, 0, 255];
        }
        let letter = extents(&font)[usize::from(b'I' - b' ')];
        assert_eq!((letter.left, letter.width), (2, 4));
    }

    #[test]
    fn tails_are_numbered_and_count_for_the_width() {
        let mut font = crate::font();
        font.height = 96;
        font.pixels.resize(128 * 96, font.pixels[0]);
        let plain = letter_widths(&font);
        assert_eq!(letter_tails(&font), [0; LETTERS]);
        // Below the `i` something reaches to the left edge of its tile.
        let at = |letter: u8| usize::from(letter - b' ') + LETTERS;
        for letter in *b"iy" {
            let (x, y) = (at(letter) % 16 * 8, at(letter) / 16 * 8);
            font.pixels[y * 128 + x] = [255; 4];
        }
        let tails = letter_tails(&font);
        assert_eq!((width(&tails, b'i'), width(&tails, b'y')), (96, 97));
        assert_eq!(tails.iter().filter(|&&n| n > 0).count(), 2);
        assert!(width(&letter_widths(&font), b'i') > width(&plain, b'i'));
    }

    #[test]
    fn pictures_begin_at_the_left_edge() {
        let pixels = std::array::from_fn(|i| (i % 8) as u8);
        let extent = Extent {
            left: 2,
            width: 3,
            tail: false,
        };
        let row = &picture(&pixels, extent, 9)[..8];
        assert_eq!(row, [2, 3, 4, 9, 9, 9, 9, 9]);
    }
}
