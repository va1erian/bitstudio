//! Gradients, waves and spotlights: lines of the picture that the compiler works out.
//!
//! Their values go to `Assets::lines`, from where `HalOp::Lines` copies them and
//! `HalOp::Spans` reads them. A value of such a type is a position in the table of rasters, which has
//! `[first line, lines, first colour, last colour]` for a gradient and
//! `[first line, period]` for a wave. A spotlight has `[first line, lines]` for all of it,
//! and then the same for its bright part. Position 0 is never used, so that it can
//! mean "nothing" in the prelude.

use std::collections::HashMap;

use rivet_mir::assets::{LINES, MAX_LINES};
use rivet_syntax::Span;

use crate::context::Context;

/// The lines made so far.
pub struct Raster {
    /// Whether the program gives lines a colour of their own.
    pub colored: bool,
    /// Whether it gives them a scroll of their own.
    pub scrolled: bool,
    /// Whether it lights a part of the picture.
    pub spotlit: bool,
    /// Begins with a screen of zeros: raised by a number, they fill with it.
    lines: Vec<u16>,
    /// The position in the table by what is there, so that nothing is there
    /// twice.
    made: HashMap<(Kind, Vec<u16>), i32>,
    /// The red, green and blue of the constants that gradients have mixed, by their number,
    /// so that each is worked out once.
    pub mixed: HashMap<usize, [u8; 3]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Gradient,
    /// Lines that repeat after so many.
    Wave(u16),
    /// Two circles by their widths, of which the first has so many lines.
    Spotlight(u16),
}

impl Default for Raster {
    fn default() -> Raster {
        Raster {
            colored: false,
            scrolled: false,
            spotlit: false,
            lines: vec![0; LINES],
            made: HashMap::new(),
            mixed: HashMap::new(),
        }
    }
}

impl Raster {
    /// The pool of the program, empty if it has no use for one.
    pub fn into_lines(self) -> Vec<u16> {
        if self.colored || self.scrolled || self.spotlit {
            self.lines
        } else {
            Vec::new()
        }
    }
}

pub fn mix(from: [u8; 3], to: [u8; 3], step: usize, steps: usize) -> [u8; 3] {
    let part = |i: usize| {
        let sum = usize::from(from[i]) * (steps - step) + usize::from(to[i]) * step;
        ((sum + steps / 2) / steps) as u8
    };
    [part(0), part(1), part(2)]
}

/// Where a wave of `size` pixels and `period` lines is on `line`.
pub fn sway(size: i16, period: u16, line: u16) -> u16 {
    let turn = f64::from(line % period) / f64::from(period);
    let exact = f64::from(size) * (turn * std::f64::consts::TAU).sin();
    // The last digits of a sine differ between computers. Without them, a half
    // is a half everywhere and a game is the same wherever it is built.
    let steady = (exact * 1e6).round() / 1e6;
    steady.round() as i16 as u16
}

/// The lines of a wave: one period, and enough after it for a screen that begins anywhere
/// in it.
pub fn wave_lines(period: u16) -> usize {
    usize::from(period) + LINES - 1
}

/// Each line of a circle whose middle is a corner of four pixels: how many pixels of either half
/// have their own middle in it. That is never none.
pub fn disc(radius: i16) -> impl Iterator<Item = u16> {
    // In halves of a pixel, so that all of it is whole numbers.
    let radius = 2 * i32::from(radius);
    let odd = |n: i32| 2 * n + 1;
    (0..radius).map(move |line| {
        let down = odd(line) - radius;
        // The pixel `n` is in it if `odd(n)` is no more than this. Found at once, as a
        // program can ask for any number of circles.
        let across = (radius.pow(2) - down.pow(2)).isqrt();
        ((across + 1) / 2).min(radius) as u16
    })
}

/// The position in the table of rasters of these lines, which are added if they are new.
/// The message is for lines that there is no room for.
pub fn store(cx: &mut Context<'_>, span: Span, kind: Kind, lines: Vec<u16>) -> Result<i32, String> {
    let key = (kind, lines);
    if let Some(at) = cx.raster.made.get(&key) {
        return Ok(*at);
    }
    let lines = &key.1;
    let first = cx.raster.lines.len();
    if first + lines.len() > MAX_LINES {
        let message =
            format!("all gradients, waves and spotlights take more than {MAX_LINES} lines");
        return Err(message);
    }
    let words = match kind {
        Kind::Gradient => vec![
            first as u16,
            lines.len() as u16,
            lines[0],
            lines[lines.len() - 1],
        ],
        Kind::Wave(period) => vec![first as u16, period],
        Kind::Spotlight(all) => {
            let [first, lines] = [first, lines.len()].map(|n| n as u16);
            vec![first, all, first + all, lines - all]
        }
    };
    cx.raster.lines.extend(lines);
    let table = &mut cx.tables[cx.pools.rasters.index()].data;
    let at = table.len() as i32;
    table.extend(words.into_iter().map(i32::from));
    cx.filled(cx.pools.rasters, span);
    cx.raster.made.insert(key, at);
    Ok(at)
}

#[cfg(test)]
mod tests {
    use super::disc;

    /// Every circle that a spotlight can have, counted pixel by pixel.
    #[test]
    fn a_circle_has_the_pixels_whose_middle_is_in_it() {
        for radius in 0..=255 {
            let across = 2 * i32::from(radius);
            let counted = (0..across).map(|line| {
                let down = 2 * line + 1 - across;
                let inside = |n: &i32| (2 * n + 1).pow(2) + down.pow(2) <= across.pow(2);
                (0..across).take_while(inside).count() as u16
            });
            assert!(disc(radius).eq(counted), "{radius}");
        }
    }
}
