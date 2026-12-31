//! The question Paint asks in a modal card before a picture is lost.
//!
//! It is a plain `TaskDialog`, which holds exactly what this needs (text and
//! command buttons), so unlike the Image dialogs it is a real dialog. It is
//! built when shown, since its text names what is lost.

use xui_core::app::Ui;
use xui_core::backend::Result;
use xui_core::widget::{TaskDialog, TaskDialogIcon};

use crate::view::Msg;

/// The card about unsaved changes or layers. Its answer is [`Msg::Unsaved`].
#[derive(Default)]
pub(in crate::view) struct UnsavedPrompt {
    dialog: Option<TaskDialog<Msg>>,
}

impl UnsavedPrompt {
    pub(in crate::view) fn is_open(&self) -> bool {
        self.dialog.as_ref().is_some_and(TaskDialog::is_open)
    }

    /// Closes the card after its answer was handled. A card closes itself when
    /// a button or key dismisses it; this makes a message that arrives by
    /// another route (a script, a test) leave the same state.
    pub(in crate::view) fn close(&self) {
        if let Some(dialog) = &self.dialog {
            dialog.close();
        }
    }

    /// Asks about the changes of the picture `name`: Save (command 0), Don't
    /// Save (command 1) or Cancel. `layers` says what a save does not keep.
    pub(in crate::view) fn ask_save(
        &mut self,
        ui: &Ui<Msg>,
        name: &str,
        layers: Option<String>,
    ) -> Result<()> {
        let mut text = format!("{name} has unsaved changes. Save them before you go on?");
        if let Some(layers) = layers {
            text = format!("{text} {layers}");
        }
        self.show(ui, "Save changes?", &text, &["Save", "Don't Save"])
    }

    /// Asks about a saved picture's `layers`: Drop layers (command 0) or Cancel.
    pub(in crate::view) fn ask_drop(&mut self, ui: &Ui<Msg>, layers: &str) -> Result<()> {
        self.show(ui, "Drop the layers?", layers, &["Drop layers"])
    }

    fn show(&mut self, ui: &Ui<Msg>, title: &str, text: &str, commands: &[&str]) -> Result<()> {
        let mut dialog = TaskDialog::new(ui, title, text)?.icon(TaskDialogIcon::Warning);
        for command in commands {
            dialog = dialog.command(command)?;
        }
        let dialog = dialog.on_action(|action| Some(Msg::Unsaved(action)));
        dialog.open();
        self.dialog = Some(dialog);
        Ok(())
    }
}
