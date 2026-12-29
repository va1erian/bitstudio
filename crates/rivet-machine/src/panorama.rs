//! Pictures of parts of something that is larger than a screen, put together.

use crate::{MachineError, encode_png};

const PIXEL: usize = 4;
/// The most pixels that a panorama has: a quarter of a gigabyte of memory.
const MOST_PIXELS: usize = 1 << 26;

/// A picture that grows with each part that is added. What no part shows is transparent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panorama {
    /// Where its upper left corner is.
    corner: (i32, i32),
    width: usize,
    height: usize,
    rgba: Vec<u8>,
    /// Whether a part did not fit.
    too_large: bool,
}

impl Panorama {
    /// Whether nothing was added.
    pub fn is_empty(&self) -> bool {
        self.rgba.is_empty()
    }

    /// The width and height.
    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    /// `width * height` RGBA pixels, row by row.
    pub fn pixels(&self) -> &[u8] {
        &self.rgba
    }

    /// Lays a part with its upper left corner at `at` over what is there. `rgba` has
    /// `width * height` pixels, row by row.
    pub fn add(&mut self, at: (i32, i32), (width, height): (u32, u32), rgba: &[u8]) {
        let (width, height) = (width as usize, height as usize);
        if width * height == 0 || !self.make_room(at, width, height) {
            return;
        }
        let left = (at.0 - self.corner.0) as usize;
        let top = (at.1 - self.corner.1) as usize;
        for (row, line) in rgba.chunks_exact(width * PIXEL).take(height).enumerate() {
            let from = ((top + row) * self.width + left) * PIXEL;
            self.rgba[from..from + line.len()].copy_from_slice(line);
        }
    }

    /// Grows until a part fits in, or says that this would be too large.
    fn make_room(&mut self, at: (i32, i32), width: usize, height: usize) -> bool {
        let old = std::mem::take(self);
        let end = |from: i32, length: usize| i64::from(from) + length as i64;
        let (mut corner, mut right, mut bottom) = (at, end(at.0, width), end(at.1, height));
        if !old.is_empty() {
            corner = (corner.0.min(old.corner.0), corner.1.min(old.corner.1));
            right = right.max(end(old.corner.0, old.width));
            bottom = bottom.max(end(old.corner.1, old.height));
        }
        let wide = (right - i64::from(corner.0)) as usize;
        let high = (bottom - i64::from(corner.1)) as usize;
        if (corner, wide, high) == (old.corner, old.width, old.height) {
            *self = old;
            return true;
        }
        if wide.saturating_mul(high) > MOST_PIXELS {
            *self = old;
            self.too_large = true;
            return false;
        }
        *self = Panorama {
            corner,
            width: wide,
            height: high,
            rgba: vec![0; wide * high * PIXEL],
            too_large: old.too_large,
        };
        self.add(old.corner, (old.width as u32, old.height as u32), &old.rgba);
        true
    }

    /// The whole as a PNG file.
    ///
    /// # Errors
    ///
    /// When there is nothing in it, or something did not fit.
    pub fn png(&self) -> Result<Vec<u8>, MachineError> {
        if self.too_large {
            let message = format!("the pictures are too far apart: {MOST_PIXELS} pixels at most");
            return Err(MachineError(message));
        }
        encode_png(self.width as u32, self.height as u32, &self.rgba)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part of one colour.
    fn part(color: u8, width: u32, height: u32) -> Vec<u8> {
        vec![color; (width * height) as usize * PIXEL]
    }

    /// The first byte of each pixel.
    fn colors(whole: &Panorama) -> Vec<u8> {
        whole.rgba.iter().step_by(PIXEL).copied().collect()
    }

    #[test]
    fn it_grows_in_all_directions() {
        let mut whole = Panorama::default();
        assert!(whole.is_empty() && whole.png().is_err());
        whole.add((5, 5), (2, 1), &part(1, 2, 1));
        assert_eq!((whole.size(), colors(&whole)), ((2, 1), vec![1, 1]));
        whole.add((4, 4), (1, 1), &part(2, 1, 1));
        assert_eq!(colors(&whole), [2, 0, 0, 0, 1, 1]);
        whole.add((6, 5), (1, 2), &part(3, 1, 2));
        assert_eq!(whole.size(), (3, 3));
        assert_eq!(colors(&whole), [2, 0, 0, 0, 1, 3, 0, 0, 3]);
        assert!(whole.png().is_ok());
    }

    #[test]
    fn it_does_not_grow_without_end() {
        let mut whole = Panorama::default();
        for at in [i32::MIN, 0, i32::MAX] {
            whole.add((at, at), (1, 1), &part(1, 1, 1));
        }
        assert_eq!(whole.size(), (1, 1));
        assert!(whole.png().expect_err("too large").0.contains("too far"));
        whole.add((0, 0), (0, 9), &[]);
        assert_eq!(whole.size(), (1, 1));
    }
}
