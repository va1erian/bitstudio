//! Helpers shared by the integration tests.

#![allow(dead_code)]

use rivet_assets::Picture;

/// A picture whose pixel at `x`, `y` is `color(x, y)`.
pub fn picture(width: u32, height: u32, color: impl Fn(u32, u32) -> [u8; 4]) -> Picture {
    let pixels = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| color(x, y))
        .collect();
    Picture {
        width,
        height,
        pixels,
    }
}

/// An opaque colour that every target tells apart for `n` in 0..64.
pub fn shade(n: u32) -> [u8; 4] {
    let level = |v: u32| (v % 4 * 85) as u8;
    [level(n), level(n / 4), level(n / 16), 255]
}

/// A picture of one opaque colour.
pub fn solid(width: u32, height: u32) -> Picture {
    picture(width, height, |_, _| shade(63))
}
