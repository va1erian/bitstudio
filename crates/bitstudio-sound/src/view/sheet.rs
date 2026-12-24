//! The track that is edited: its steps, the cursor among them, and what can be
//! done to them.
//!
//! Every change here gives the text that `notes` should have. The sheet itself
//! changes when the text has, so that a change that is only tried leaves
//! nothing behind.

use std::ops::Range;

use rivet_compiler::MAX_STEPS;

use super::Struck;
use super::msg::NoteAction;
use crate::model::{KEYS, LOWEST_KEY, word};
use crate::text::{Edit, Item, Notes, Place};

/// The steps of a track that is edited.
#[derive(Clone, Debug)]
pub(super) struct Sheet {
    place: Place,
    pub notes: Notes,
    /// Frames per step.
    pub speed: u32,
    /// Where notes are entered; it may be after the last step.
    pub cursor: usize,
    /// What is selected goes from here to the cursor.
    anchor: Option<usize>,
    /// The steps that a new note lasts.
    pub length: usize,
    /// The instruments that notes can name.
    pub drums: Vec<String>,
    /// What was struck last.
    last: String,
}

impl Default for Sheet {
    fn default() -> Sheet {
        Sheet {
            place: Place::of(Item::Piece(String::new())),
            notes: Notes::new(""),
            speed: 1,
            cursor: 0,
            anchor: None,
            length: 1,
            drums: Vec::new(),
            last: "C4".to_owned(),
        }
    }
}

/// What a word of `notes` strikes.
pub(super) fn struck(word: &str) -> Option<Struck> {
    match (word, rivet_compiler::pitch(word)) {
        ("." | "-", _) => None,
        (_, Some(pitch)) => {
            let key = ((pitch / 16) as u8).checked_sub(LOWEST_KEY)?;
            Some(Struck::Key(key))
        }
        (_, None) => Some(Struck::Named(word.to_owned())),
    }
}

impl Sheet {
    /// Takes over the text of a track. The cursor stays if it is the same one.
    pub fn show(&mut self, place: Place, notes: &str, speed: u32) {
        if place != self.place {
            (self.cursor, self.anchor) = (0, None);
        }
        (self.place, self.notes, self.speed) = (place, Notes::new(notes), speed.max(1));
        self.cursor = self.cursor.min(self.count());
        self.anchor = self.anchor.map(|anchor| anchor.min(self.count()));
    }

    pub fn count(&self) -> usize {
        self.notes.words().len()
    }

    /// The selected steps.
    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor?;
        let range = anchor.min(self.cursor)..anchor.max(self.cursor);
        (!range.is_empty()).then_some(range)
    }

    /// Moves the cursor. `extend` selects what it passes.
    pub fn go(&mut self, step: usize, extend: bool) {
        self.anchor = match extend {
            true => self.anchor.or(Some(self.cursor)),
            false => None,
        };
        self.cursor = step.min(self.count());
    }

    /// The selected steps, or those of the note at the cursor.
    fn chosen(&self) -> Range<usize> {
        let count = self.count();
        let steps = self.selection().unwrap_or_else(|| {
            let struck = self.notes.struck(self.cursor);
            struck.map_or(self.cursor..self.cursor, |step| {
                step..step + self.notes.length(step)
            })
        });
        steps.start.min(count)..steps.end.min(count)
    }

    /// The change that gives the track these steps, unless it has them.
    pub fn write(&self, notes: &Notes) -> Vec<Edit> {
        if *notes == self.notes || notes.words().len() > MAX_STEPS {
            return Vec::new();
        }
        vec![Edit::string(self.place.clone(), "notes", &notes.text())]
    }

    /// Strikes `word` at the cursor, which goes on to where it ends.
    pub fn enter(&mut self, word: &str) -> Vec<Edit> {
        let mut notes = self.notes.clone();
        notes.strike(self.cursor, self.length, word);
        word.clone_into(&mut self.last);
        self.write_to(notes, self.cursor + self.length)
    }

    /// Strikes the last note again.
    pub fn enter_last(&mut self) -> (Vec<Edit>, Option<Struck>) {
        let last = self.last.clone();
        (self.enter(&last), struck(&last))
    }

    /// Makes the step at the cursor silent, or lets the note before it go on.
    pub fn enter_pause(&mut self, hold: bool) -> Vec<Edit> {
        let mut notes = self.notes.clone();
        let end = self.cursor + 1;
        if end > self.count() {
            notes.resize(end);
        }
        let before = self.cursor.checked_sub(1).and_then(|s| notes.struck(s));
        match before {
            Some(step) if hold => {
                let word = notes.words()[step].clone();
                notes.strike(step, end - step, &word);
            }
            _ => notes.clear(self.cursor..end),
        }
        self.write_to(notes, end)
    }

    /// Takes the step before the cursor back.
    pub fn back(&mut self) -> Vec<Edit> {
        let Some(step) = self.cursor.checked_sub(1) else {
            return Vec::new();
        };
        let mut notes = self.notes.clone();
        let step = notes.struck(step).unwrap_or(step);
        notes.clear(step..self.cursor);
        self.write_to(notes, step)
    }

    /// Makes the note at the cursor longer or shorter, and the next ones too.
    pub fn stretch(&mut self, by: isize) -> Vec<Edit> {
        let mut notes = self.notes.clone();
        let Some(step) = notes.struck(self.cursor) else {
            self.length = self.length.saturating_add_signed(by).clamp(1, MAX_STEPS);
            return Vec::new();
        };
        let length = notes.length(step).saturating_add_signed(by).max(1);
        let word = notes.words()[step].clone();
        notes.clear(step..step + 1);
        notes.strike(step, length, &word);
        self.length = length;
        self.write(&notes)
    }

    fn write_to(&mut self, notes: Notes, cursor: usize) -> Vec<Edit> {
        if notes.words().len() > MAX_STEPS {
            return Vec::new();
        }
        let edits = self.write(&notes);
        // Until the text is shown again, the cursor may be ahead of it.
        (self.cursor, self.anchor) = (cursor, None);
        edits
    }

    /// The words of what is chosen, to be pasted here or into a text.
    pub fn copy(&self) -> Option<String> {
        let words = self.notes.words().get(self.chosen())?;
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// Puts the notes in `text` at the cursor, or `None` if it has other words.
    pub fn paste(&mut self, text: &str) -> Option<Vec<Edit>> {
        let words = Notes::new(text).words().to_vec();
        let known = |word: &String| match struck(word) {
            Some(Struck::Named(name)) => self.drums.contains(&name),
            _ => true,
        };
        if words.is_empty() || !words.iter().all(known) {
            return None;
        }
        let at = self.selection().map_or(self.cursor, |range| range.start);
        let mut notes = self.notes.clone();
        notes.paste(at, &words);
        Some(self.write_to(notes, at + words.len()))
    }

    /// Does something to what is chosen.
    pub fn act(&mut self, action: NoteAction) -> (Vec<Edit>, Option<Struck>) {
        let steps = self.chosen();
        let mut notes = self.notes.clone();
        match action {
            NoteAction::SelectAll => {
                (self.anchor, self.cursor) = (Some(0), self.count());
                return (Vec::new(), None);
            }
            NoteAction::Clear => notes.clear(steps),
            NoteAction::Raise(by) => {
                notes.respell(steps.clone(), |word| self.raised(word, by));
                let first = notes.words().get(steps.start);
                let heard = first.and_then(|word| struck(word));
                return (self.write(&notes), heard);
            }
            NoteAction::Repeat => {
                let words = notes.words()[steps.clone()].to_vec();
                notes.paste(steps.end, &words);
                let edits = self.write(&notes);
                if !edits.is_empty() {
                    (self.anchor, self.cursor) = (Some(steps.end), steps.end + words.len());
                }
                return (edits, None);
            }
        }
        (self.write(&notes), None)
    }

    /// `word` so many semitones higher; an instrument that is named gives way to
    /// the one that many rows further up.
    fn raised(&self, word: &str, by: i8) -> Option<String> {
        match struck(word)? {
            Struck::Key(key) => {
                let key = key.checked_add_signed(by).filter(|key| *key < KEYS)?;
                Some(crate::model::word(LOWEST_KEY + key))
            }
            Struck::Named(name) => {
                let at = self.drums.iter().position(|drum| *drum == name)?;
                self.drums
                    .get(at.checked_add_signed(-isize::from(by))?)
                    .cloned()
            }
        }
    }

    /// The word of a key.
    pub fn key(key: u8) -> String {
        word(LOWEST_KEY + key)
    }

    /// Remembers what the pointer has struck.
    pub fn remember(&mut self, word: &str, length: usize) {
        word.clone_into(&mut self.last);
        self.length = length;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(notes: &str) -> Sheet {
        let mut sheet = Sheet {
            drums: vec!["kick".into(), "hat".into()],
            ..Sheet::default()
        };
        sheet.show(Place::of(Item::Piece("M".into())), notes, 6);
        sheet
    }

    /// Makes the change as the host does, and returns the text.
    fn done(sheet: &mut Sheet, edits: &[Edit]) -> String {
        if let [Edit::Set(place, _, text)] = edits {
            sheet.show(place.clone(), text.trim_matches('"'), 6);
        }
        sheet.notes.text()
    }

    #[test]
    fn notes_are_entered_step_by_step() {
        let mut sheet = sheet("C4 . | . .");
        sheet.length = 2;
        let edits = sheet.enter("D4");
        assert_eq!(done(&mut sheet, &edits), "D4 - | . .");
        let edits = sheet.enter_pause(false);
        assert_eq!(
            (done(&mut sheet, &edits), sheet.cursor),
            ("D4 - | . .".into(), 3)
        );
        for word in ["kick", "E4"] {
            let edits = sheet.enter(word);
            done(&mut sheet, &edits);
        }
        assert_eq!(
            (sheet.notes.text().as_str(), sheet.cursor),
            ("D4 - | . kick | - E4 | -", 7)
        );
        let edits = sheet.enter_pause(true);
        assert_eq!(done(&mut sheet, &edits), "D4 - | . kick | - E4 | - -");
        let edits = sheet.back();
        assert_eq!(
            (done(&mut sheet, &edits), sheet.cursor),
            ("D4 - | . kick | - . | . .".into(), 5)
        );
    }

    #[test]
    fn ranges_are_copied_moved_and_repeated() {
        let mut sheet = sheet("C4 - | kick . | Bb3 .");
        sheet.go(4, true);
        assert_eq!(sheet.copy().as_deref(), Some("C4 - kick ."));
        let (edits, heard) = sheet.act(NoteAction::Raise(-1));
        assert_eq!(done(&mut sheet, &edits), "B3 - | hat . | Bb3 .");
        assert_eq!(heard, Some(Struck::Key(35)));
        let (edits, _) = sheet.act(NoteAction::Repeat);
        assert_eq!(done(&mut sheet, &edits), "B3 - | hat . | B3 - | hat .");
        assert_eq!(sheet.selection(), Some(4..8));
        assert_eq!(sheet.paste("not notes"), None);
        let edits = sheet.paste("E4 | hat").expect("notes");
        assert_eq!(done(&mut sheet, &edits), "B3 - | hat . | E4 hat | hat .");
        sheet.act(NoteAction::SelectAll);
        let (edits, _) = sheet.act(NoteAction::Clear);
        assert_eq!(done(&mut sheet, &edits), ". . | . . | . . | . .");
    }

    #[test]
    fn a_track_never_gets_too_many_steps() {
        let mut sheet = sheet(&"C4 ".repeat(MAX_STEPS));
        sheet.go(MAX_STEPS, false);
        assert_eq!(sheet.enter("C4"), []);
        assert_eq!(sheet.cursor, MAX_STEPS);
        assert_eq!(sheet.paste("C4 D4"), Some(Vec::new()));
        sheet.go(MAX_STEPS - 1, false);
        assert_eq!(sheet.stretch(1), []);
    }
}
