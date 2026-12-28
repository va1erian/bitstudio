//! Textures that move, such as water and fire.

use super::Texture;

/// The most textures of a program that move.
pub const MAX_MOVING: usize = 16;

/// The words of [`HalOp::Paint`](crate::HalOp::Paint) in the list of a frame.
pub const PAINT_WORDS: usize = 6;

/// A console copies whole words of 16 bits, which have so many pixels at most. The sides of
/// a frame are a multiple of it.
pub const PAINT_STEP: u16 = 4;

/// A texture on faces that shows the frames of a picture one after the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moving {
    /// The texture, as large as a frame. It has the first one until it is painted.
    pub texture: u16,
    /// The one that has all frames, from left to right and then down, in the same colours.
    pub frames: u16,
    /// For how many 60ths of a second each frame is seen.
    pub pace: u8,
}

impl Moving {
    /// How many columns and rows of frames there are, if both textures are there and fit.
    pub fn grid(self, textures: &[Texture]) -> Option<[u16; 2]> {
        let [shown, all] = [self.texture, self.frames].map(|n| textures.get(usize::from(n)));
        let (shown, all) = (shown?, all?);
        let times = |all: u16, one: u16| {
            let fits = one > 0 && one.is_multiple_of(PAINT_STEP) && all.is_multiple_of(one);
            fits.then(|| all / one)
        };
        let grid = [
            times(all.width, shown.width)?,
            times(all.height, shown.height)?,
        ];
        (self.pace > 0 && shown.palette == all.palette).then_some(grid)
    }
}

impl Texture {
    /// The part at `left`, `top` with the size of `width` by `height`, which is on it.
    pub fn part(&self, [left, top]: [u16; 2], [width, height]: [u16; 2]) -> Texture {
        let rows = self.pixels.chunks_exact(self.width.into());
        let rows = rows.skip(top.into()).take(height.into());
        let pixels = rows.flat_map(|row| &row[usize::from(left)..][..usize::from(width)]);
        Texture {
            width,
            height,
            palette: self.palette.clone(),
            pixels: pixels.copied().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture that has the number of its frame of 4 by 4 at each pixel.
    fn frames(across: u16, down: u16) -> Texture {
        let pixel = |x: u16, y: u16| (y / 4 * across + x / 4) as u8;
        let rows = 0..down * 4;
        Texture {
            width: across * 4,
            height: down * 4,
            palette: vec![1; 16],
            pixels: rows
                .flat_map(|y| (0..across * 4).map(move |x| pixel(x, y)))
                .collect(),
        }
    }

    #[test]
    fn a_part_of_a_texture_is_one() {
        let all = frames(3, 2);
        assert_eq!(all.part([8, 4], [4, 4]).pixels, [5; 16]);
        assert_eq!(all.part([0, 0], [12, 8]), all);
    }

    #[test]
    fn frames_fill_their_picture() {
        let all = frames(3, 2);
        let grid = |shown: Texture, pace| {
            let moving = Moving {
                texture: 1,
                frames: 0,
                pace,
            };
            moving.grid(&[all.clone(), shown])
        };
        let one = all.part([0, 0], [4, 4]);
        assert_eq!(grid(one.clone(), 8), Some([3, 2]));
        assert_eq!(grid(one.clone(), 0), None);
        assert_eq!(grid(all.part([0, 0], [8, 4]), 8), None);
        assert_eq!(grid(all.part([0, 0], [4, 2]), 8), None);
        let other = Texture {
            palette: vec![2; 16],
            ..one
        };
        assert_eq!(grid(other, 8), None);
    }
}
