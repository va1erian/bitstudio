//! The guard before the picture is replaced or left: Reload, Paste into New
//! Image and Quit first ask about unsaved changes, and about layers, which the
//! file does not have.
//!
//! The pending action waits in `PaintApp::after` while the card is up. It runs
//! when the save succeeded or the user chose to go on, and is dropped on Cancel
//! or a failed write.

use xui_core::app::Ui;
use xui_core::widget::TaskDialogAction;

use super::commands::PasteKind;
use super::{Msg, PaintApp};

/// What waits for the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum After {
    /// Read the file again.
    Reload,
    /// Quit the application.
    Quit,
    /// Paste the clipboard picture as a new image.
    PasteNewImage,
}

impl PaintApp {
    /// Whether the picture has changes the file (or a fresh start) lacks.
    pub(super) fn dirty(&self) -> bool {
        self.model.is_floating() || self.saved.is_dirty(self.model.selection())
    }

    /// Records that the picture is as saved (or opened, or new).
    pub(super) fn mark_clean(&mut self) {
        self.saved
            .mark_clean(self.model.history(), self.model.selection());
    }

    /// Runs `after`, first asking when something would be lost.
    pub(super) fn guard(&mut self, ui: &Ui<Msg>, after: After) {
        let layers = self.model.layers_note();
        let asked = match (self.dirty(), layers) {
            (true, layers) => self.unsaved.ask_save(ui, &self.doc_name(), layers),
            (false, Some(layers)) => self.unsaved.ask_drop(ui, &layers),
            (false, None) => return self.proceed(ui, after),
        };
        match asked {
            Ok(()) => self.after = Some(after),
            Err(error) => {
                self.message = Some(format!("Could not ask about unsaved changes: {error}"));
            }
        }
    }

    /// Does what the guard was holding.
    fn proceed(&mut self, ui: &Ui<Msg>, after: After) {
        match after {
            After::Reload => self.open(),
            After::Quit => ui.quit(),
            After::PasteNewImage => self.finish_paste(PasteKind::NewImage),
        }
    }

    /// The card was answered. Its first command is Save if there is something
    /// to save; every other one goes on.
    pub(super) fn unsaved_answer(&mut self, ui: &Ui<Msg>, action: TaskDialogAction) {
        self.unsaved.close();
        ui.focus(self.canvas.id());
        match action {
            // The save runs `after` itself once it has written the file.
            TaskDialogAction::Command(0) if self.dirty() => self.save_requested(ui),
            TaskDialogAction::Command(_) => self.finish_after(ui),
            TaskDialogAction::Cancel => self.after = None,
        }
    }

    /// Runs the pending `after`, if any.
    pub(super) fn finish_after(&mut self, ui: &Ui<Msg>) {
        if let Some(after) = self.after.take() {
            self.proceed(ui, after);
        }
    }
}
