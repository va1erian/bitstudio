//! The Sound face of a sound file, and hearing what it shows.
//!
//! A sound file can be shown in two ways: as text, or as the songs, effects and
//! instruments that the text declares. Both are the same document: what is
//! changed on the Sound face is written into the text, where it is one step to
//! undo.

mod faces;
mod forms;
mod listen;

pub(super) use faces::Faces;
pub(super) use listen::Listening;

use super::msg::{Cmd, Msg};
use super::state::Studio;
use super::tab::{Tab, TextPage};
use bitstudio_sound::text::{Edit, Splice, edited};
use bitstudio_sound::{Action, Book, Entry, NoteAction, SoundMsg, SoundView};

impl Studio {
    /// The current tab's faces and its number, if it is a sound file.
    fn faces(&self) -> Option<(u64, &Faces)> {
        let tab = self.current_tab()?;
        Some((tab.id, tab.text()?.faces.as_ref()?))
    }

    /// The view of the current tab and its number, if its Sound face is shown.
    fn sound_view(&self) -> Option<(u64, &SoundView<Msg>)> {
        let (tab, faces) = self.faces()?;
        faces.open().then_some((tab, &faces.view))
    }

    /// Whether the current tab shows its Sound face.
    pub(super) fn sound_shown(&self) -> bool {
        self.sound_view().is_some()
    }

    /// The pieces of the current tab's Sound face.
    pub(super) fn shown_pieces(&self) -> Option<Vec<String>> {
        self.sound_view()?;
        let pieces = self.listening.book().pieces(self.current_tab()?.name());
        Some(pieces.iter().map(|piece| piece.name.clone()).collect())
    }

    /// The name of what is chosen on the current tab's Sound face.
    pub(super) fn shown_sound(&self) -> Option<String> {
        let (_, view) = self.sound_view()?;
        Some(view.chosen()?.name().to_owned())
    }

    /// What the current tab's Sound face says about it.
    pub(super) fn sound_remark(&self) -> Option<String> {
        Some(self.sound_view()?.1.remark())
    }

    /// Takes over what the last check read. Text that has changed since is
    /// newer.
    pub(super) fn set_book(&mut self, mut book: Book) {
        for page in self.tabs.iter().filter_map(Tab::text) {
            let (name, text) = (&page.document.name, page.document.text());
            // Code counts too: sound files name its constants.
            if book.text(name).is_some_and(|old| old != text) {
                book = book.with(name, text);
            }
        }
        self.listening.set_book(book);
        if !self.listening.trying() {
            self.refresh_sounds();
        }
    }

    /// Shows what the sources say now in the Sound faces.
    pub(super) fn refresh_sounds(&mut self) {
        for page in self.tabs.iter().filter_map(Tab::text) {
            if let Some(faces) = &page.faces {
                let name = &page.document.name;
                faces.view.show(&self.ui, self.listening.book(), name);
                faces.view.hear(self.listening.heard);
            }
        }
        self.keep_playing();
    }

    /// Shows what the text says instead of what was tried.
    fn give_up_trial(&mut self) {
        self.listening.try_book(None);
        self.refresh_sounds();
    }

    /// Takes over the text of files that were read again. Otherwise the next
    /// edit would be made to the old notes.
    pub(super) fn sounds_reloaded(&mut self) {
        self.listening.try_book(None);
        let book = self.listening.book().clone();
        self.set_book(book);
    }

    /// The text of the current tab has changed. Its Sound face does not wait for
    /// the next check.
    pub(super) fn sounds_edited(&mut self) {
        if !self.sound_shown() {
            return;
        }
        let Some(page) = self.current_text() else {
            return;
        };
        let (name, text) = (&page.document.name, page.document.text());
        let book = self.listening.book().with(name, text);
        self.listening.set_book(book);
        self.listening.try_book(None);
        self.refresh_sounds();
    }

    /// Shows the current file as text, or its sounds.
    pub(super) fn show_face(&mut self, sound: bool) {
        let ui = self.ui.clone();
        let Some(index) = self.current_index() else {
            return;
        };
        let Some(faces) = self.tabs[index].text_mut().and_then(|p| p.faces.as_mut()) else {
            return;
        };
        let same = sound == faces.open();
        // The button that was pressed has gone up, even if nothing changes.
        faces.turn(sound, &ui);
        if !same {
            self.sounds_edited();
            self.leave_sound();
            self.focus_editor();
        }
    }

    /// Changes to the other face.
    pub(super) fn switch_face(&mut self) {
        if let Some((_, faces)) = self.faces() {
            self.show_face(!faces.open());
        }
    }

    pub(super) fn sound_message(&mut self, message: SoundMsg) {
        let ui = self.ui.clone();
        let Some((_, view)) = self.sound_view() else {
            return;
        };
        match message {
            SoundMsg::Choose(row) => {
                if view.choose(&ui, row) {
                    self.sound_chosen();
                }
            }
            SoundMsg::Play => self.play_or_stop(),
            SoundMsg::Again(row) => {
                view.choose(&ui, row);
                self.play_chosen();
            }
            SoundMsg::Hear(target) => self.hear(target),
            SoundMsg::PlayFrom(frame) => self.play_from(frame),
            SoundMsg::Strike(note) => self.hear_change(Some(note)),
            SoundMsg::Edit { edits, done, note } => {
                if done {
                    self.write_sound(&edits);
                } else {
                    self.try_sound(&edits);
                }
                self.hear_change(note);
            }
            SoundMsg::Revert => self.give_up_trial(),
            SoundMsg::LetGo => {
                self.press(None);
                self.give_up_trial();
            }
            SoundMsg::Key(key) => {
                let edits = key.map_or_else(Vec::new, |key| view.enter(key));
                self.press(key);
                if !edits.is_empty() {
                    self.write_sound(&edits);
                }
            }
            SoundMsg::Do(action) => self.act_on_sound(action),
            SoundMsg::Locked => {
                view.show_copy();
                self.say(
                    "Built-in instruments are locked: press “Make my own copy” to change this one",
                );
            }
            SoundMsg::Ask(question) => self.ask_about_sound(question),
            SoundMsg::Look(look) => {
                view.look(&ui, look);
                // Another track may be silent now.
                self.keep_playing();
            }
        }
    }

    fn act_on_sound(&mut self, action: Action) {
        let ui = self.ui.clone();
        let Some((_, view)) = self.sound_view() else {
            return;
        };
        let outcome = view.act(self.listening.book(), action);
        if outcome.edits.is_empty() || !self.write_sound(&outcome.edits) {
            return;
        }
        if let Some((_, view)) = self.sound_view() {
            view.follow(&ui, &outcome);
        }
        let instrument = matches!(self.chosen_sound(), Some((_, Entry::Instrument(_))));
        if outcome.choose.is_some() {
            self.sound_chosen();
        } else if instrument || outcome.note.is_some() {
            self.hear_change(outcome.note);
        }
    }

    /// Shows and plays what the text would be with `edits`.
    fn try_sound(&mut self, edits: &[Edit]) {
        let Some(page) = self.current_text() else {
            return;
        };
        let Some(text) = edited(page.document.text(), edits) else {
            return;
        };
        let trial = self.listening.book().with(&page.document.name, &text);
        self.listening.try_book(Some(trial));
        self.refresh_sounds();
    }

    /// Makes `edits` in the text, as one step to undo. False if what they change
    /// is not there.
    fn write_sound(&mut self, edits: &[Edit]) -> bool {
        self.listening.try_book(None);
        let Some(tab) = self.current_tab() else {
            return false;
        };
        let (id, Some(page)) = (tab.id, tab.text()) else {
            return false;
        };
        let text = page.document.text();
        let Some(new) = edited(text, edits) else {
            self.say("Nothing was changed: the text has a mistake there");
            self.refresh_sounds();
            return false;
        };
        match Splice::between(text, &new) {
            Some(splice) => {
                replace(page, &splice);
                self.edited(id);
            }
            None => self.refresh_sounds(),
        }
        true
    }

    /// What a command of the Edit menu does on the Sound face: true if it is
    /// not for the text either.
    pub(super) fn sound_takes(&mut self, command: Cmd) -> bool {
        let ui = self.ui.clone();
        let Some((_, view)) = self.sound_view() else {
            return false;
        };
        match command {
            Cmd::Undo | Cmd::Redo => return false,
            Cmd::Copy | Cmd::Cut => {
                let lists = view.lists(&ui);
                if let Some(text) = view.copy(&ui) {
                    self.clipboard.set(&ui, &text);
                    if command == Cmd::Cut && !lists {
                        self.act_on_sound(Action::Notes(NoteAction::Clear));
                    }
                }
            }
            Cmd::Paste => {
                let text = self.clipboard.get(&ui);
                match view.paste(&text) {
                    Some(edits) if !edits.is_empty() => {
                        self.write_sound(&edits);
                    }
                    Some(_) => {}
                    None => self.say("The clipboard has no notes"),
                }
            }
            Cmd::SelectAll => self.act_on_sound(Action::Notes(NoteAction::SelectAll)),
            _ => {}
        }
        true
    }
}

fn replace(page: &TextPage, splice: &Splice) {
    let editor = page.editor.get();
    editor.replace(splice.start, splice.end, &splice.text);
}
