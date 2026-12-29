//! Mixing colours that a machine lacks from those it has, by error diffusion (Floyd and
//! Steinberg, "An Adaptive Algorithm for Spatial Greyscale", 1976).

use super::colors::{Choice, Rgb, distance, nearest};
use super::{SIDE, Tile};

/// The code of every pixel of a picture `width` pixels wide. `choices` has what a pixel at
/// `x`, `y` can be, or nothing where it is black and no error may go.
pub(super) fn diffuse<'a>(
    pixels: &[Rgb],
    width: usize,
    choices: impl Fn(usize, usize) -> &'a [Choice],
) -> Vec<u8> {
    let mut codes = vec![0; pixels.len()];
    // What the pixels of this line and the next still owe, in sixteenths.
    let mut owed = [vec![[0; 3]; width + 2], vec![[0; 3]; width + 2]];
    for (y, line) in pixels.chunks(width).enumerate() {
        // Every other line goes back, or the error would run to one side.
        let back = y % 2 == 1;
        for step in 0..width {
            let x = if back { width - 1 - step } else { step };
            let choices = choices(x, y);
            if choices.is_empty() {
                continue;
            }
            let wanted = corrected(line[x], owed[0][x + 1]);
            let (_, choice) = nearest(choices, wanted);
            codes[y * width + x] = choice.code;
            let (ahead, behind) = if back { (x, x + 2) } else { (x + 2, x) };
            spread(wanted, choice.color, |part, seven, three, five, one| {
                owed[0][ahead][part] += seven;
                owed[1][behind][part] += three;
                owed[1][x + 1][part] += five;
                owed[1][ahead][part] += one;
            });
        }
        owed.swap(0, 1);
        owed[1].fill([0; 3]);
    }
    codes
}

/// How far a tile looks from what it should be, if it is mixed from `choices`: mostly how
/// far the mean of 4x4 pixels is, as at a distance, and a little how far each pixel is.
/// Without the first, tiles beside each other would get palettes that mix to different
/// colours, and show as squares.
pub(super) fn seen(choices: &[Choice], tile: &Tile) -> i64 {
    let mut owed = [[[0; 3]; SIDE + 2]; SIDE + 1];
    let mut off = [[[0; 3]; SIDE]; SIDE];
    let mut single = 0;
    for (y, line) in tile.as_chunks::<SIDE>().0.iter().enumerate() {
        for (x, &pixel) in line.iter().enumerate() {
            let wanted = corrected(pixel, owed[y][x + 1]);
            let (_, choice) = nearest(choices, wanted);
            single += distance(choice.color, pixel);
            off[y][x] = std::array::from_fn(|part| choice.color[part] - pixel[part]);
            spread(wanted, choice.color, |part, seven, three, five, one| {
                owed[y][x + 2][part] += seven;
                owed[y + 1][x][part] += three;
                owed[y + 1][x + 1][part] += five;
                owed[y + 1][x + 2][part] += one;
            });
        }
    }
    const BLOCK: usize = 4;
    let places = SIDE + 1 - BLOCK;
    let mut blocks = 0;
    for (top, left) in (0..places).flat_map(|top| (0..places).map(move |left| (top, left))) {
        let lines = off[top..top + BLOCK].iter();
        let cells = lines.flat_map(|line| &line[left..left + BLOCK]);
        let sum = cells.fold([0; 3], |sum: Rgb, one| {
            std::array::from_fn(|part| sum[part] + one[part])
        });
        blocks += distance(sum.map(|part| part / (BLOCK * BLOCK) as i32), [0; 3]);
    }
    // Both as sums over all pixels.
    let pixels = (SIDE * SIDE) as i64;
    blocks * pixels / (places * places) as i64 + single / 16
}

fn corrected(pixel: Rgb, owed: Rgb) -> Rgb {
    std::array::from_fn(|part| (pixel[part] + owed[part] / 16).clamp(0, 255))
}

/// Shares what is missing between `wanted` and `got` out: seven sixteenths to the pixel
/// ahead, and three, five and one to those below.
fn spread(wanted: Rgb, got: Rgb, mut give: impl FnMut(usize, i32, i32, i32, i32)) {
    for part in 0..3 {
        let missing = wanted[part] - got[part];
        give(part, 7 * missing, 3 * missing, 5 * missing, missing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREYS: [Choice; 2] = [
        Choice {
            color: [0; 3],
            code: 0,
        },
        Choice {
            color: [255; 3],
            code: 1,
        },
    ];

    #[test]
    fn half_the_pixels_make_half_the_light() {
        let codes = diffuse(&[[128; 3]; 64 * 64], 64, |_, _| &GREYS);
        let light = codes.iter().filter(|&&code| code == 1).count();
        assert!((1950..2150).contains(&light), "{light}");
    }

    #[test]
    fn a_colour_that_is_there_stays() {
        let codes = diffuse(&[[255; 3]; 256], 16, |_, _| &GREYS);
        assert_eq!(codes, [1; 256]);
    }

    #[test]
    fn no_error_goes_where_it_is_black() {
        let pixels: Vec<Rgb> = (0..256)
            .map(|i| [if i < 128 { 100 } else { 0 }; 3])
            .collect();
        let codes = diffuse(&pixels, 16, |_, y| if y < 8 { &GREYS[..] } else { &[] });
        assert!(codes[..128].contains(&1));
        assert_eq!(codes[128..], [0; 128]);
    }

    #[test]
    fn a_mix_looks_nearer_than_a_flat_colour() {
        let tile = [[128; 3]; 64];
        let dark = [GREYS[0]];
        assert!(seen(&GREYS, &tile) < seen(&dark, &tile) / 4);
        assert_eq!(seen(&GREYS, &[[255; 3]; 64]), 0);
    }
}
