//! What changes from one line of the picture to the next: `HalOp::Lines`.

use super::HEIGHT;

const LINES: usize = HEIGHT as usize;

/// A value for every line of the picture.
#[derive(Clone)]
pub(crate) struct LineTable {
    /// Meaningful once `used`.
    values: [u16; LINES],
    /// The lines written since the last frame ended.
    written: [bool; LINES],
    /// Whether the program ever wrote any; until then the picture has one
    /// value for all lines, kept elsewhere.
    used: bool,
}

impl LineTable {
    pub(super) const fn new() -> LineTable {
        LineTable {
            values: [0; LINES],
            written: [false; LINES],
            used: false,
        }
    }

    /// Sets the lines from `y` on to `source`, each raised by `add`. Returns
    /// false when they do not all fit in the picture.
    pub(crate) fn write(&mut self, y: usize, source: &[u16], add: u16) -> bool {
        let lines = y..y + source.len();
        let Some(values) = self.values.get_mut(lines.clone()) else {
            return false;
        };
        for (value, line) in values.iter_mut().zip(source) {
            *value = line.wrapping_add(add);
        }
        self.written[lines].fill(true);
        self.used |= !source.is_empty();
        true
    }

    /// Ends the frame, or returns the first line it left out. A frame writes
    /// all lines or none.
    pub(super) fn finish(&mut self) -> Result<(), usize> {
        let gap = self.written.iter().position(|written| !written);
        let any = self.written.contains(&true);
        self.written.fill(false);
        gap.filter(|_| any).map_or(Ok(()), Err)
    }

    /// The value of line `y`, if lines have values of their own.
    pub(super) fn get(&self, y: usize) -> Option<u16> {
        self.used.then(|| self.values[y])
    }
}
