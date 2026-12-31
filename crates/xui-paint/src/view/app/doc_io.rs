//! Save and Open: always the one file the host's storage stands for.

use std::path::Path;

use xui_core::app::Ui;

use super::{Msg, PaintApp};

impl PaintApp {
    /// The document's file name, or `untitled`.
    pub(super) fn doc_name(&self) -> String {
        let path = self.storage.path();
        let name = path.as_deref().and_then(Path::file_name);
        name.map_or_else(
            || "untitled".to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// The window title for the current document: `name.ext* - Paint`, the
    /// star while there are unsaved changes.
    pub(super) fn title(&self) -> String {
        let star = if self.dirty() { "*" } else { "" };
        format!("{}{star} - Paint", self.doc_name())
    }

    /// Saves, then does what waited for that. A failed save drops it.
    pub(super) fn save_requested(&mut self, ui: &Ui<Msg>) {
        if self.save() {
            self.finish_after(ui);
        } else {
            self.after = None;
        }
    }

    /// Saves the picture through the storage, reporting the outcome.
    fn save(&mut self) -> bool {
        let result = self
            .model
            .save_bytes()
            .and_then(|bytes| self.storage.save(&bytes));
        let saved = result.is_ok();
        self.message = Some(match result {
            Ok(()) => match self.model.layers_note() {
                Some(note) => format!("Saved. {note}"),
                None => "Saved".to_string(),
            },
            Err(error) => format!("Save failed: {error}"),
        });
        if saved {
            self.mark_clean();
        }
        saved
    }

    /// Opens what the storage holds. Decodes first, then swaps, so a failed
    /// load leaves the canvas intact.
    pub(super) fn open(&mut self) {
        let Some(bytes) = self.storage.load() else {
            self.message = Some("Open failed: nothing stored".to_string());
            return;
        };
        self.message = Some(match self.model.open_bytes(&bytes) {
            Ok(()) => {
                self.cursor = None;
                self.mark_clean();
                if let Some(opened) = &self.opened {
                    opened();
                }
                "Opened".to_string()
            }
            Err(error) => format!("Open failed: {error}"),
        });
    }

    /// Has `opened` told of each picture read from the storage.
    pub fn on_opened(&mut self, opened: impl Fn() + 'static) {
        self.opened = Some(Box::new(opened));
    }
}
