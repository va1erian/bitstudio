//! The picture editor as a widget of the host's window.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::app::{Embedded, Ui};
use xui_core::backend::WidgetId;
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::widget::Placeable;
use xui_paint::Msg;
use xui_paint::view::Command;

use super::{OnMove, Picture, PictureWindow, Placement};
use crate::EditorError;
use crate::window::{Editor, Slot};

/// Keys and rows that mean something else in the host's window: Ctrl+O opens a
/// project there.
const WITHHELD: [Msg; 1] = [Msg::Open];

/// What the host wants to hear from a [`PictureTab`].
pub struct TabHooks<M> {
    /// The user wants the picture in a window of its own. The editor has given
    /// it up, and the host drops the widget.
    pub on_move: OnMove,
    /// The message for the picture getting or losing unsaved changes.
    pub on_dirty: Box<dyn Fn() -> M>,
    /// The message for the editor having closed itself, asked by its user.
    pub on_close: Box<dyn Fn() -> M>,
}

/// What the host's menu can ask of a [`PictureTab`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureCommand {
    /// Undo the last change.
    Undo,
    /// Make the change undone last again.
    Redo,
    /// Cut the selected pixels.
    Cut,
    /// Copy the selected pixels.
    Copy,
    /// Paste a picture.
    Paste,
    /// Select every pixel.
    SelectAll,
    /// Give the picture up, to be shown in a window.
    Move,
}

impl PictureCommand {
    fn message(self) -> Msg {
        match self {
            PictureCommand::Undo => Msg::Undo,
            PictureCommand::Redo => Msg::Redo,
            PictureCommand::Cut => Msg::Command(Command::Cut),
            PictureCommand::Copy => Msg::Command(Command::Copy),
            PictureCommand::Paste => Msg::Command(Command::Paste),
            PictureCommand::SelectAll => Msg::Command(Command::SelectAll),
            PictureCommand::Move => Msg::Move,
        }
    }
}

/// A picture's editor in a widget of the host's. Dropping it closes the editor
/// without a question.
pub struct PictureTab<M: 'static> {
    app: Embedded<M, Msg>,
    canvas: WidgetId,
    dirty: Rc<Cell<bool>>,
    path: PathBuf,
}

impl Picture {
    /// Edits the picture in a widget, which the host gives to a layout.
    ///
    /// # Errors
    ///
    /// When the widgets cannot be made. The picture still has all it had.
    pub fn in_widget<M: 'static>(
        &self,
        ui: &Ui<M>,
        hooks: TabHooks<M>,
    ) -> Result<PictureTab<M>, EditorError> {
        let host = ui.clone();
        let on_dirty = hooks.on_dirty;
        let placement = Placement {
            move_label: "&Detach to a Window",
            withheld: &WITHHELD,
            on_move: hooks.on_move,
            on_dirty: Box::new(move || host.emit(on_dirty())),
        };
        let mut outcome = Err(EditorError::other("the editor was not built"));
        let app = ui
            .embed(|child| {
                let built =
                    PictureWindow::create(child, self, Some(placement)).map_err(EditorError::other);
                Slot::new(built, &mut outcome, |app| (app.canvas(), app.dirty_flag()))
            })
            .map_err(EditorError::other)?;
        let (canvas, dirty) = outcome?;
        Ok(PictureTab {
            app: app.on_close(move || Some((hooks.on_close)())),
            canvas,
            dirty,
            path: self.path().to_owned(),
        })
    }
}

impl<M: 'static> PictureTab<M> {
    /// The file being edited.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the picture has changes the file does not have.
    pub fn has_unsaved_changes(&self) -> bool {
        self.dirty.get()
    }

    /// Saves the picture. False when it is not in the file now: the editor
    /// then says why, or asks its user what to do.
    pub fn save(&self) -> bool {
        // Pasted or moved pixels become part of the picture first.
        self.app.send_now(Msg::FloatCommit);
        self.app.send_now(Msg::Save);
        !self.dirty.get()
    }

    /// Does `command` at once.
    pub fn run(&self, command: PictureCommand) {
        self.app.send_now(command.message());
    }

    /// Gives the keyboard to the picture.
    pub fn focus(&self, ui: &Ui<M>) {
        ui.focus(self.canvas);
    }
}

impl<M: 'static> Placeable<M> for PictureTab<M> {
    fn id(&self) -> WidgetId {
        self.app.id()
    }

    fn measure(&self, ui: &Ui<M>, constraints: Constraints) -> Size {
        self.app.measure(ui, constraints)
    }

    fn placed(&self, ui: &Ui<M>, rect: Rect) {
        self.app.placed(ui, rect);
    }
}
