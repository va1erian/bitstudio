//! The part of the picture that is seen: `HalOp::Spans` and `HalOp::Spotlight`.

use std::ops::Range;

use super::{HEIGHT, WIDTH};

const LINES: usize = HEIGHT as usize;
/// The windows that `HalOp::Spans` names.
pub(crate) const WINDOWS: usize = 3;
/// The numbers of the bright window, and of the other on lines with all of the front layer.
const BRIGHT: usize = 1;
const FRONT_WHOLE: usize = 2;

/// The part of a window that some lines get.
pub(crate) struct Span<'a> {
    pub lines: Range<usize>,
    /// How far it goes to each side of `x`, or nothing if it is all that is `within`.
    pub widths: Option<&'a [u16]>,
    pub x: i32,
    pub within: Range<i32>,
}

/// One line of the picture.
#[derive(Clone)]
struct Line {
    /// What is seen, and what of that is bright.
    seen: Range<usize>,
    bright: Range<usize>,
    /// Whether the front layer is seen everywhere.
    front_whole: bool,
    /// Which of the two parts this frame gave.
    written: [bool; 2],
}

pub(crate) struct Spotlight {
    /// Whether it hides anything.
    pub on: bool,
    lines: Vec<Line>,
}

impl Spotlight {
    pub(super) fn new() -> Spotlight {
        let line = Line {
            seen: 0..0,
            bright: 0..0,
            front_whole: false,
            written: [false; 2],
        };
        Spotlight {
            on: false,
            lines: vec![line; LINES],
        }
    }

    /// Gives lines their part of a window, or says why it cannot.
    pub(crate) fn set(&mut self, window: usize, part: Span<'_>) -> Result<(), String> {
        let Range { start, end } = part.within;
        if start > WIDTH || end > WIDTH {
            return Err(format!("the pixels {start} to {end} leave the picture"));
        }
        let (first, count) = (part.lines.start, part.lines.len());
        let lines = self.lines.get_mut(part.lines);
        let lines = lines.ok_or_else(|| format!("{count} lines from {first} leave the picture"))?;
        for (at, line) in lines.iter_mut().enumerate() {
            let (left, right) = match part.widths {
                None => (start, end),
                Some(widths) => {
                    let wide = i32::from(widths[at]);
                    if !(1..=255).contains(&wide) {
                        return Err(format!("a window cannot be {wide} pixels to each side"));
                    }
                    (start.max(part.x - wide), end.min(part.x + wide))
                }
            };
            let pixels = if left < right {
                left as usize..right as usize
            } else {
                0..0
            };
            if window == BRIGHT {
                line.bright = pixels;
            } else {
                line.seen = pixels;
                line.front_whole = window == FRONT_WHOLE;
            }
            line.written[usize::from(window == BRIGHT)] = true;
        }
        Ok(())
    }

    /// Ends the frame, or says which line it left out. A frame gives a window all its lines
    /// or none.
    pub(super) fn finish(&mut self) -> Result<(), String> {
        for window in [0, BRIGHT] {
            let any = self.lines.iter().any(|line| line.written[window]);
            let gap = self.lines.iter().position(|line| !line.written[window]);
            if let Some(line) = gap.filter(|_| any) {
                return Err(format!("the frame left out line {line} of window {window}"));
            }
        }
        for line in &mut self.lines {
            line.written = [false; 2];
        }
        Ok(())
    }

    /// The pixels of line `y` on which the front layer, or anything else, is seen.
    pub(super) fn shows(&self, y: usize, front: bool) -> Range<usize> {
        let line = &self.lines[y];
        if !self.on || front && line.front_whole {
            return 0..WIDTH as usize;
        }
        line.seen.clone()
    }

    /// The pixels of line `y` that are half as bright: those that are in one of the windows.
    pub(super) fn dim(&self, y: usize) -> [Range<usize>; 2] {
        if !self.on {
            return [0..0, 0..0];
        }
        let Line { seen, bright, .. } = &self.lines[y];
        let between = |a: usize, b: usize| a.min(b)..a.max(b);
        if seen.start.max(bright.start) >= seen.end.min(bright.end) {
            return [seen.clone(), bright.clone()];
        }
        [
            between(seen.start, bright.start),
            between(seen.end, bright.end),
        ]
    }
}
