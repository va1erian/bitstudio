//! Writing the map and reading it again, without destroying what another
//! program wrote to the file in the meantime.

use rivet_assets::Map;
use xui_core::app::Ui;

use super::file::read;
use super::view::MapView;
use crate::EditorError;
use crate::map::Document;
use crate::project::{changed_on_disk, write_atomic};

impl<M: 'static> MapView<M> {
    /// Writes the file and tells the save hook. The failure is also shown in
    /// the status bar.
    ///
    /// A file that changed since it was read or written here is left alone:
    /// [`take_conflict`](MapView::take_conflict) then tells the host to ask
    /// whether to [`overwrite`](MapView::overwrite) or
    /// [`reload`](MapView::reload).
    pub fn save(&mut self) -> Result<(), EditorError> {
        let changed = changed_on_disk(&self.path, &self.disk).inspect_err(|error| {
            self.state.borrow_mut().message = Some(format!("Save failed: {error}"));
        })?;
        if changed {
            self.conflict = true;
            let what = "another program changed the file; it was not overwritten";
            self.state.borrow_mut().message = Some(format!("Save failed: {what}"));
            return Err(EditorError::file(&self.path, what));
        }
        self.overwrite()
    }

    /// Writes the file whatever it holds now.
    pub fn overwrite(&mut self) -> Result<(), EditorError> {
        let result = {
            let mut state = self.state.borrow_mut();
            state.finish_drag();
            state.editor.document.end_stroke();
            let text = state.editor.document.map().to_text().into_bytes();
            let result = write_atomic(&self.path, &text);
            match &result {
                Ok(()) => {
                    self.disk = text;
                    state.editor.document.mark_saved();
                    state.message = Some("Saved".to_string());
                }
                Err(error) => state.message = Some(format!("Save failed: {error}")),
            }
            result
        };
        if result.is_ok() {
            (self.on_saved)(&self.path);
        }
        result
    }

    /// Whether a save was refused since the last call because the file had
    /// changed.
    pub fn take_conflict(&mut self) -> bool {
        std::mem::take(&mut self.conflict)
    }

    /// Takes up the file as it is now, giving up the changes made here and
    /// their history. A file that cannot be read leaves everything as it was.
    pub fn reload(&mut self, ui: &Ui<M>) -> Result<(), EditorError> {
        let outcome = read(&self.path).map(|(disk, map)| {
            self.disk = disk;
            let mut state = self.state.borrow_mut();
            state.finish_drag();
            state.editor.document = Document::new(map);
            let map: &Map = state.editor.document.map();
            state.map.cells = (u32::from(map.width), u32::from(map.height));
            state.reload_tiles();
        });
        match &outcome {
            Ok(()) => self.sized = (0, 0),
            Err(error) => {
                self.state.borrow_mut().message = Some(format!("Reload failed: {error}"));
            }
        }
        self.sync(ui);
        outcome
    }
}
