//! Changing notes with the mouse. Everything is counted from where the pointer
//! went down and from the notes as they were then, so going back undoes it.

use super::sheet::{Sheet, struck};
use super::{SoundMsg, Struck};
use crate::text::Notes;

/// What the pointer does to a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hold {
    /// It takes it elsewhere.
    Move,
    /// It pulls at its end.
    Stretch,
}

/// A note that is held.
#[derive(Clone, Debug)]
pub(super) struct Pencil {
    hold: Hold,
    /// The notes before, and the word and length of the one that is held.
    before: Notes,
    word: String,
    step: usize,
    length: usize,
    /// Where the pointer took it, in steps from the start of the track.
    grabbed: usize,
    /// How it is now: its word, first step and length.
    now: (String, usize, usize),
    /// Whether it is new.
    new: bool,
}

impl Pencil {
    /// Takes the note struck at `step`, by its step `grabbed`.
    pub fn take(sheet: &Sheet, step: usize, grabbed: usize, hold: Hold) -> Option<Pencil> {
        let word = sheet.notes.words().get(step)?.clone();
        let length = sheet.notes.length(step);
        let mut before = sheet.notes.clone();
        before.clear(step..step + length);
        Some(Pencil {
            hold,
            before,
            now: (word.clone(), step, length),
            word,
            step,
            length,
            grabbed,
            new: false,
        })
    }

    /// A new note, as long as the last one if there is room.
    pub fn draw(sheet: &Sheet, step: usize, word: &str) -> Pencil {
        let words = sheet.notes.words();
        let free = (step + 1..words.len()).take_while(|step| !sheet.notes.strikes(*step));
        let room = match step < words.len() {
            true => 1 + free.count(),
            false => sheet.length,
        };
        let length = sheet.length.min(room).max(1);
        Pencil {
            hold: Hold::Stretch,
            before: sheet.notes.clone(),
            word: word.to_owned(),
            step,
            length,
            grabbed: step + length - 1,
            now: (word.to_owned(), step, length),
            new: true,
        }
    }

    /// The notes with this one where it is now.
    fn notes(&self) -> Notes {
        let mut notes = self.before.clone();
        notes.strike(self.now.1, self.now.2, &self.now.0);
        notes
    }

    /// The change that shows it as it is now.
    pub fn say(&self, sheet: &Sheet, done: bool, note: Option<Struck>) -> SoundMsg {
        SoundMsg::Edit {
            edits: sheet.write(&self.notes()),
            done,
            note,
        }
    }

    /// Follows the pointer to `step` and the row of `word`. True if that changes
    /// anything.
    pub fn follow(&mut self, step: usize, word: &str, count: usize) -> bool {
        let by = step as isize - self.grabbed as isize;
        let now = match self.hold {
            Hold::Stretch => {
                let length = self.length.saturating_add_signed(by).max(1);
                (self.word.clone(), self.step, length)
            }
            Hold::Move => {
                let last = count.saturating_sub(self.length);
                let to = self.step.saturating_add_signed(by).min(last);
                (word.to_owned(), to, self.length)
            }
        };
        let changed = now != self.now;
        self.now = now;
        changed
    }

    /// What it strikes, if that has another pitch than before.
    pub fn heard(&self) -> Option<Struck> {
        struck(&self.now.0)
    }

    pub fn word(&self) -> &str {
        &self.now.0
    }

    /// Its first step and its length.
    pub fn place(&self) -> (usize, usize) {
        (self.now.1, self.now.2)
    }

    /// Whether letting go now leaves everything as it was.
    pub fn unchanged(&self) -> bool {
        !self.new && self.now == (self.word.clone(), self.step, self.length)
    }
}
