//! Writing the level and reading it again, without destroying what another program wrote to
//! the file in the meantime.

use rivet_space::Level;
use xui_core::app::Ui;

use super::file::read;
use super::state::{placed_on, same};
use super::view::LevelView;
use crate::EditorError;

impl<M: 'static> LevelView<M> {
    /// Writes the file and tells the save hook. The failure is also shown in the status bar.
    ///
    /// A file that changed since it was read or written here is left alone:
    /// [`take_conflict`](LevelView::take_conflict) then tells the host to ask whether to
    /// [`overwrite`](LevelView::overwrite) or [`reload`](LevelView::reload).
    ///
    /// # Errors
    ///
    /// The file changed, or cannot be written.
    pub fn save(&mut self) -> Result<(), EditorError> {
        let checked = self.file.check();
        self.told("Save failed", checked)?;
        self.overwrite()
    }

    /// Writes the file whatever it holds now.
    ///
    /// # Errors
    ///
    /// It cannot be written.
    pub fn overwrite(&mut self) -> Result<(), EditorError> {
        let text = self.state.borrow().level().to_text();
        let written = self.file.write(text);
        self.told("Save failed", written)?;
        {
            let mut state = self.state.borrow_mut();
            state.editor.document.mark_saved();
            state.message = Some("Saved".to_string());
        }
        self.file.tell_saved();
        Ok(())
    }

    /// Shows a failure in the status bar, too.
    fn told(&self, what: &str, outcome: Result<(), EditorError>) -> Result<(), EditorError> {
        outcome.inspect_err(|error| {
            self.state.borrow_mut().message = Some(format!("{what}: {error}"));
        })
    }

    /// Whether a save was refused since the last call because the file had changed.
    pub fn take_conflict(&mut self) -> bool {
        self.file.take_conflict()
    }

    /// Takes up the file as it is now, giving up the changes made here and their history. A
    /// file that cannot be read leaves everything as it was.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a level.
    pub fn reload(&mut self, ui: &Ui<M>) -> Result<(), EditorError> {
        let outcome = read(self.file.path()).map(|(disk, level)| self.adopt(disk, level));
        let outcome = self.told("Reload failed", outcome);
        self.sync(ui);
        outcome
    }

    /// Reads the level again if another program changed its file and nothing here would be
    /// lost. A host that embeds a [`LevelView`] calls this every so often, as a level's window
    /// does.
    pub fn check_file(&mut self, ui: &Ui<M>) {
        if self.take_up_changes(ui) {
            self.sync(ui);
        }
    }

    /// [`check_file`](LevelView::check_file) without bringing the widgets up to date. True when
    /// the level was read again.
    ///
    /// Unsaved changes and a drag keep the level as it is; saving then asks what to do. A file
    /// that is gone or cannot be read is left for later, as another program may still be
    /// writing it.
    pub(super) fn take_up_changes(&mut self, ui: &Ui<M>) -> bool {
        if self.state.borrow().grip.is_some() {
            return false;
        }
        let Ok((disk, level)) = read(self.file.path()) else {
            return false;
        };
        // With changes there is nothing to do, and whoever is typing goes on.
        if self.file.is(&disk) || self.has_unsaved_changes() {
            return false;
        }
        // A number typed and not yet taken is a change like any other.
        self.finish_typing(ui);
        if self.state.borrow().editor.document.is_dirty() {
            return false;
        }
        // What is typed next must not go to whatever the fields then show.
        if self.is_typing(ui) {
            self.focus_canvas(ui);
        }
        self.adopt(disk, level);
        let message = "Read again: the file changed".to_string();
        self.state.borrow_mut().message.get_or_insert(message);
        true
    }

    /// Edits `level`, read from `disk`, from now on. The history goes: undoing into the old
    /// level would save over what the other program did. The camera stays where it is, and so
    /// does the choice of something that still exists.
    fn adopt(&mut self, disk: Vec<u8>, level: Level) {
        self.file.read_as(disk);
        let mut state = self.state.borrow_mut();
        state.let_go();
        state.editor.adopt(level);
        // It may have other meshes.
        state.reload();
    }

    /// Chooses what is on a line of the file, counting from 1. The level may have changed
    /// since, so that what is there is looked up in the level as it is now.
    pub(super) fn show_line(&mut self, line: usize, ui: &Ui<M>) {
        self.take_up_changes(ui);
        let Ok((_, level)) = read(self.file.path()) else {
            return;
        };
        let mut state = self.state.borrow_mut();
        let found = placed_on(&level, line).and_then(|index| level.placed.get(index));
        let index = found.and_then(|one| same(state.level(), &one.what));
        if let Some(index) = index {
            state.choose(index);
        }
    }
}
