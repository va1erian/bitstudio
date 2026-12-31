//! An editor as a widget of the host's window.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::backend::WidgetId;
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::widget::Placeable;

use crate::EditorError;
use crate::asset::OnMove;
use crate::window::{Ask, Editor, EditorCommand, Flags, Slot};

/// What the host wants to hear from an [`EditorTab`].
pub struct TabHooks<M> {
    /// The user wants the file in a window of its own. The editor has given it up, and the
    /// host drops the widget.
    pub on_move: OnMove,
    /// The message for the file getting or losing unsaved changes, or layers.
    pub on_dirty: Box<dyn Fn() -> M>,
    /// The message for the editor having closed itself, asked by its user.
    pub on_close: Box<dyn Fn() -> M>,
}

/// An editor in a widget of the host's. Dropping it closes the editor without a question.
pub struct EditorTab<M: 'static> {
    app: Rc<dyn Placeable<M>>,
    ask: Box<dyn Fn(Ask)>,
    canvas: Option<WidgetId>,
    flags: Flags,
    path: PathBuf,
}

impl<M: 'static> EditorTab<M> {
    /// Runs the editor that `build` makes for the file at `path` in a widget.
    pub(crate) fn open<A: Editor>(
        ui: &Ui<M>,
        path: PathBuf,
        on_close: Box<dyn Fn() -> M>,
        build: impl FnOnce(&mut Ui<A::Msg>) -> Result<A, EditorError>,
    ) -> Result<EditorTab<M>, EditorError> {
        let mut outcome = Err(EditorError::other("the editor was not built"));
        let app = ui
            .embed(|child| {
                Slot::new(build(child), &mut outcome, |app| {
                    (app.canvas(), Flags::of(app))
                })
            })
            .map_err(EditorError::other)?;
        let (canvas, flags) = outcome?;
        let app = Rc::new(app.on_close(move || Some(on_close())));
        let asked = Rc::clone(&app);
        let ask = move |ask| {
            A::messages(ask)
                .into_iter()
                .for_each(|msg| asked.send_now(msg))
        };
        Ok(EditorTab {
            app,
            ask: Box::new(ask),
            canvas,
            flags,
            path,
        })
    }

    /// The file being edited.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether there are changes the file does not have.
    pub fn has_unsaved_changes(&self) -> bool {
        self.flags.dirty.get()
    }

    /// Whether it is a picture with layers, which its file cannot keep.
    pub fn has_layers(&self) -> bool {
        self.flags.layered.get()
    }

    /// Takes up what is half done, such as a number being typed, as a change. Ask for it
    /// before [`has_unsaved_changes`](EditorTab::has_unsaved_changes) decides what is lost.
    pub fn settle(&self) {
        (self.ask)(Ask::Settle);
    }

    /// Saves the file. False when what is edited is not in the file now: the editor then
    /// says why, or asks its user what to do.
    pub fn save(&self) -> bool {
        (self.ask)(Ask::Save);
        !self.flags.dirty.get()
    }

    /// Does `command` at once.
    pub fn run(&self, command: EditorCommand) {
        (self.ask)(Ask::Do(command));
    }

    /// Does what [`EditorWindow::reload_assets`](crate::EditorWindow::reload_assets) does.
    pub fn reload_assets(&self) {
        (self.ask)(Ask::Reload);
    }

    /// Does what [`EditorWindow::show_line`](crate::EditorWindow::show_line) does.
    pub fn show_line(&self, line: usize) {
        (self.ask)(Ask::ShowLine(line));
    }

    /// Gives the keyboard to the editor.
    pub fn focus(&self, ui: &Ui<M>) {
        if let Some(canvas) = self.canvas {
            ui.focus(canvas);
        }
    }
}

impl<M: 'static> Placeable<M> for EditorTab<M> {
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
