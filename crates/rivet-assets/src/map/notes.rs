//! The parts of a map file that say nothing to the compiler.

/// The comments and blank lines of a map file. Lines are kept as written; a
/// comment at the end of a line keeps the space ahead of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapNotes {
    /// The lines above `map WIDTH HEIGHT`.
    pub(super) header: Vec<String>,
    /// The comment after `map WIDTH HEIGHT`, or nothing.
    pub(super) header_end: String,
    /// What goes with each row, from the top.
    pub(super) rows: Vec<RowNote>,
    /// The lines after the last row.
    pub(super) end: Vec<String>,
}

/// The comments that stay with one row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RowNote {
    pub(super) above: Vec<String>,
    pub(super) end: String,
}

impl MapNotes {
    /// The notes of a map cut or grown to `height` rows: what stood with a row
    /// that is gone goes with it.
    #[must_use]
    pub fn resized(&self, height: u16) -> MapNotes {
        let mut notes = self.clone();
        notes.rows.truncate(usize::from(height));
        notes.trim();
        notes
    }

    /// Forgets rows at the bottom that have nothing to keep, so that equal
    /// files make equal maps.
    pub(super) fn trim(&mut self) {
        while self.rows.last() == Some(&RowNote::default()) {
            self.rows.pop();
        }
    }
}
