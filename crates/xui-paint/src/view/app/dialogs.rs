//! The question about a pasted picture that is larger than the canvas.

use xui_core::app::Ui;
use xui_core::backend::Result;
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};

use crate::view::Msg;

/// The answer to "the pasted picture is larger than the canvas".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PasteSize {
    /// Grow the canvas to hold the picture.
    Expand,
    /// Keep the canvas; the picture hangs over the edge.
    Keep,
}

/// The oversized-paste question: expand the canvas (command 0), keep its size
/// (command 1) or cancel the paste. Built per open so the message can name the
/// two sizes.
#[derive(Default)]
pub(super) struct PasteSizePrompt {
    dialog: Option<TaskDialog<Msg>>,
}

impl PasteSizePrompt {
    pub(super) fn is_open(&self) -> bool {
        self.dialog.as_ref().is_some_and(TaskDialog::is_open)
    }

    /// Hides the card without an answer.
    pub(super) fn close(&self) {
        if let Some(dialog) = &self.dialog {
            dialog.close();
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &Ui<Msg>,
        picture: (u32, u32),
        canvas: (u32, u32),
    ) -> Result<()> {
        let text = format!(
            "The picture ({} x {}) is larger than the canvas ({} x {}). Expand the canvas to fit it?",
            picture.0, picture.1, canvas.0, canvas.1
        );
        let dialog = TaskDialog::new(ui, "Paste", &text)?
            .icon(TaskDialogIcon::Info)
            .command("Expand canvas")?
            .command("Keep size")?
            .on_action(|action| match action {
                TaskDialogAction::Command(0) => Some(Msg::PasteExpand),
                TaskDialogAction::Command(_) => Some(Msg::PasteKeep),
                TaskDialogAction::Cancel => Some(Msg::PasteCancel),
            });
        dialog.open();
        self.dialog = Some(dialog);
        Ok(())
    }
}
