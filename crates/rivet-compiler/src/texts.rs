//! Where the texts of a program are, and what the 16 bits of a `text` say.
//!
//! A text is its length followed by its letters. Values below [`FAR`] are the
//! byte where that begins in `__TEXT`. The others count steps of [`STEP`] bytes
//! through the tables `__FAR_TEXT_0` to `__FAR_TEXT_3`, which `prelude/texts.rv`
//! reads, so that 16 bits reach five tables. Small programs only have the first
//! and pay no padding.

use std::collections::HashMap;

use rivet_mir::TableId;
use rivet_syntax::Span;

use crate::context::{Checked, Context, Reported};
use crate::program::MAX_TABLE_BYTES;

/// The value of the first text outside `__TEXT`.
pub const FAR: u16 = 0x8000;

/// How many tables follow `__TEXT`.
pub const FAR_TABLES: usize = 4;

/// What a text outside `__TEXT` begins on a multiple of.
const STEP: usize = 4;

/// The most bytes the tables after the first one hold.
const FAR_BYTES: usize = FAR_TABLES * MAX_TABLE_BYTES;

// Every value from `FAR` up must be a place in the far tables, and each must have one.
const _: () = assert!(FAR_BYTES / STEP == u16::MAX as usize + 1 - FAR as usize);

/// The texts that are placed, and how full the tables are.
#[derive(Default)]
pub struct Texts {
    values: HashMap<String, u16>,
    /// The end of the last text in the far tables, counted through all of them.
    far_end: usize,
    /// Whether the program was told that it has too many, which once is enough.
    full: bool,
}

/// Where a new text goes.
#[derive(Debug, PartialEq, Eq)]
enum Place {
    /// At the end of `__TEXT`.
    Near(usize),
    /// So many bytes into the far tables.
    Far(usize),
}

impl Texts {
    /// Finds room for `size` bytes, when `__TEXT` has `near` bytes. No text is
    /// in two tables.
    fn place(&mut self, near: usize, size: usize) -> Option<Place> {
        if near + size <= MAX_TABLE_BYTES {
            return Some(Place::Near(near));
        }
        let mut start = self.far_end.next_multiple_of(STEP);
        if start % MAX_TABLE_BYTES + size > MAX_TABLE_BYTES {
            start = start.next_multiple_of(MAX_TABLE_BYTES);
        }
        if start + size > FAR_BYTES {
            return None;
        }
        self.far_end = start + size;
        Some(Place::Far(start))
    }
}

impl Texts {
    /// All texts, by their value.
    pub fn by_value(&self) -> HashMap<i32, String> {
        let texts = self.values.iter();
        texts
            .map(|(text, value)| (i32::from(*value), text.clone()))
            .collect()
    }
}

impl Context<'_> {
    /// The value of a `text`, which is placed in the tables if it is new.
    pub fn text(&mut self, span: Span, text: &str) -> Checked<i32> {
        if let Some(value) = self.texts.values.get(text) {
            return Ok(i32::from(*value));
        }
        if text.len() > 255 || !text.bytes().all(|b| (b' '..=b'~').contains(&b)) {
            return self.error(span, "a text has at most 255 characters, all of them ASCII");
        }
        let near = self.tables[self.pools.text.index()].data.len();
        let value = match self.texts.place(near, 1 + text.len()) {
            Some(Place::Near(at)) => {
                self.append(self.pools.text, at, text);
                at as u16
            }
            Some(Place::Far(at)) => {
                let table = self.pools.far_texts[at / MAX_TABLE_BYTES];
                self.append(table, at % MAX_TABLE_BYTES, text);
                FAR + (at / STEP) as u16
            }
            None => return self.too_many_texts(span),
        };
        self.texts.values.insert(text.into(), value);
        Ok(i32::from(value))
    }

    /// Writes a text at `at` of a table, which is at or after the end of the
    /// last one. A table that nothing was written to holds one byte, as no
    /// table may be empty; writing at 0 takes its place.
    fn append(&mut self, table: TableId, at: usize, text: &str) {
        let data = &mut self.tables[table.index()].data;
        data.resize(at, 0);
        data.push(text.len() as i32);
        data.extend(text.bytes().map(i32::from));
    }

    fn too_many_texts<T>(&mut self, span: Span) -> Checked<T> {
        if std::mem::replace(&mut self.texts.full, true) {
            return Err(Reported);
        }
        let kib = (MAX_TABLE_BYTES + FAR_BYTES) / 1024;
        self.error(span, format!("the texts take more than {kib} KiB"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_goes_into_the_first_table_while_it_fits() {
        let mut texts = Texts::default();
        let end = MAX_TABLE_BYTES;
        assert_eq!(texts.place(end - 10, 10), Some(Place::Near(end - 10)));
        assert_eq!(texts.place(end - 10, 11), Some(Place::Far(0)));
    }

    #[test]
    fn far_texts_begin_on_a_step_and_stay_in_one_table() {
        let mut texts = Texts::default();
        let full = MAX_TABLE_BYTES;
        assert_eq!(texts.place(full, 5), Some(Place::Far(0)));
        assert_eq!(texts.place(full, 1), Some(Place::Far(8)));
        texts.far_end = MAX_TABLE_BYTES - 8;
        assert_eq!(texts.place(full, 9), Some(Place::Far(MAX_TABLE_BYTES)));
        texts.far_end = FAR_BYTES - 256;
        assert_eq!(texts.place(full, 256), Some(Place::Far(FAR_BYTES - 256)));
        assert_eq!(texts.place(full, 1), None);
    }
}
