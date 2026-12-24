//! The list of what a file declares, and of the instruments that come with the
//! language.

use std::sync::Arc;

use xui_core::icon::{IconRef, Lucide};
use xui_core::widget::ListModel;

use crate::model::{Book, Instrument, Kind, Piece, Problems};
use crate::text::Item;

/// What a row of the list stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A song or an effect.
    Piece(Arc<Piece>),
    /// An instrument.
    Instrument(Arc<Instrument>),
}

impl Entry {
    /// Its name in the program.
    pub fn name(&self) -> &str {
        match self {
            Entry::Piece(piece) => &piece.name,
            Entry::Instrument(instrument) => &instrument.name,
        }
    }

    /// What is wrong with it.
    pub(super) fn problems(&self) -> &Problems {
        match self {
            Entry::Piece(piece) => &piece.problems,
            Entry::Instrument(instrument) => &instrument.problems,
        }
    }

    /// Its declaration, if the project has it.
    pub fn item(&self) -> Option<Item> {
        match self {
            Entry::Piece(piece) => Some(Item::Piece(piece.name.clone())),
            Entry::Instrument(instrument) if instrument.builtin => None,
            Entry::Instrument(instrument) => Some(Item::Instrument(instrument.name.clone())),
        }
    }

    /// Whether `other` is a later or earlier state of this.
    pub(super) fn is(&self, other: &Entry) -> bool {
        let kind = |entry: &Entry| match entry {
            Entry::Piece(_) => (true, false),
            Entry::Instrument(instrument) => (false, instrument.builtin),
        };
        kind(self) == kind(other) && self.name() == other.name()
    }
}

/// What a face lists for `file`: its songs, effects and instruments, and then
/// those that come with the language and are not replaced.
pub(super) fn entries(book: &Book, file: &str) -> Vec<Entry> {
    let pieces = book.pieces(file).iter().cloned().map(Entry::Piece);
    let own = book.instruments(file).iter().cloned();
    let others = book.band().into_iter().filter(|other| other.builtin);
    let instruments = own.chain(others).map(Entry::Instrument);
    pieces.chain(instruments).collect()
}

/// `m:ss` for a number of frames.
pub(super) fn time(frames: u32) -> String {
    let seconds = frames / 60;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The length of a piece. Effects are too short for minutes.
pub(super) fn length(piece: &Piece) -> String {
    match piece.kind {
        Kind::Song => time(piece.frames()),
        Kind::Effect => format!("{:.2} s", piece.frames() as f32 / 60.0),
    }
}

/// The rows: a name and what there is to say about it.
pub(super) struct Rows(Vec<([String; 2], Lucide)>);

impl Rows {
    pub fn new(entries: &[Entry]) -> Rows {
        let row = |entry: &Entry| {
            let (note, problems, icon) = match entry {
                Entry::Piece(piece) => {
                    let icon = match piece.kind {
                        Kind::Song => Lucide::Disc,
                        Kind::Effect => Lucide::Volume2,
                    };
                    (length(piece), &piece.problems, icon)
                }
                Entry::Instrument(instrument) => {
                    let (note, icon) = match instrument.builtin {
                        true => ("built in", Lucide::Lock),
                        false => ("", Lucide::Settings),
                    };
                    (note.to_owned(), &instrument.problems, icon)
                }
            };
            let icon = match problems.everywhere() {
                Some(_) => Lucide::CircleX,
                None => icon,
            };
            ([entry.name().to_owned(), note], icon)
        };
        Rows(entries.iter().map(row).collect())
    }
}

impl ListModel for Rows {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, row: usize, column: usize) -> Option<&str> {
        self.0.get(row)?.0.get(column).map(String::as_str)
    }

    fn icon(&self, row: usize) -> Option<IconRef> {
        Some(IconRef::Lucide(self.0.get(row)?.1))
    }
}
