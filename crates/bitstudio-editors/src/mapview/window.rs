//! The map editor in a window of its own.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::Dip;
use xui_core::app::{App, Ui};
use xui_core::backend::{PlatformSpec, Result};
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};

use super::file::MapFile;
use super::view::{MapMsg, MapView, map_shortcut};
use crate::window::{Editor, open_editor};
use crate::{EditorError, EditorWindow};

/// The window's size at 96 dpi.
const SIZE: (f32, f32) = (1100.0, 720.0);

/// How often the window looks at its file. Another program writes it while
/// this window is in the background, where no input says so.
const CHECK_MS: u32 = 1000;

/// The messages of a map editor window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapWindowMsg {
    /// The editor's own.
    View(MapMsg),
    /// A key of the editor's, which a field with the keyboard may need.
    Shortcut(MapMsg),
    /// Time to see whether another program changed the file.
    CheckFile,
    /// The window's close button.
    Close,
    /// The answer to the open question. "Save changes?": command 0 saves, 1
    /// discards. "The file has changed": command 0 overwrites, 1 reloads.
    Answer(TaskDialogAction),
}

/// What the window is asking.
#[derive(Clone, Copy)]
enum Question {
    /// What to do with unsaved changes before closing.
    Unsaved,
    /// What to do about a save that failed while closing.
    Failed,
    /// What to do about a file that changed on disk; `closing` closes the
    /// window once it is overwritten.
    Changed { closing: bool },
}

/// The app of a map editor window. [`open_map`] makes one in a secondary
/// window; [`MapWindow::build`] makes one for a window the host already has.
pub struct MapWindow {
    view: MapView<MapWindowMsg>,
    prompt: Option<(Question, TaskDialog<MapWindowMsg>)>,
    dirty: Rc<Cell<bool>>,
    name: String,
}

impl MapWindow {
    /// Builds the editor of `file` in the window of `ui`. `on_saved` is told
    /// the path after each save.
    pub fn build(
        ui: &mut Ui<MapWindowMsg>,
        file: MapFile,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<MapWindow> {
        let name = file.name();
        let (mut view, layout) = MapView::new(file, ui.dpi(), on_saved, MapWindowMsg::View);
        ui.root(layout)?;
        ui.on_close(|| Some(MapWindowMsg::Close));
        ui.every(CHECK_MS, MapWindowMsg::CheckFile);
        ui.on_key(|key, modifiers| map_shortcut(key, modifiers).map(MapWindowMsg::Shortcut));
        view.sync(ui);
        let window = MapWindow {
            view,
            prompt: None,
            dirty: Rc::new(Cell::new(false)),
            name,
        };
        window.retitle(ui);
        Ok(window)
    }

    /// The editor in the window.
    pub fn view(&self) -> &MapView<MapWindowMsg> {
        &self.view
    }

    fn retitle(&self, ui: &Ui<MapWindowMsg>) {
        let star = if self.dirty.get() { "*" } else { "" };
        ui.set_window_title(&format!("{}{star} - Map", self.name));
    }

    fn follow_changes(&mut self, ui: &Ui<MapWindowMsg>) {
        let dirty = self.view.has_unsaved_changes();
        if self.dirty.replace(dirty) != dirty {
            self.retitle(ui);
        }
    }

    fn ask(&mut self, ui: &mut Ui<MapWindowMsg>, question: Question, title: &str, message: &str) {
        let commands = match question {
            Question::Unsaved => ["Save", "Don't Save"],
            Question::Failed => ["Try again", "Don't Save"],
            Question::Changed { .. } => ["Overwrite", "Reload"],
        };
        let dialog = TaskDialog::new(ui, title, message)
            .and_then(|dialog| dialog.icon(TaskDialogIcon::Warning).command(commands[0]))
            .and_then(|dialog| dialog.command(commands[1]));
        match dialog {
            Ok(dialog) => {
                let dialog = dialog.on_action(|action| Some(MapWindowMsg::Answer(action)));
                dialog.open();
                self.prompt = Some((question, dialog));
            }
            // Without a way to ask, keeping the window open loses nothing.
            Err(error) => ui.set_window_title(&format!("{} - {error}", self.name)),
        }
    }

    fn ask_changed(&mut self, ui: &mut Ui<MapWindowMsg>, closing: bool) {
        let message = format!("Another program changed {}.", self.name);
        let question = Question::Changed { closing };
        self.ask(ui, question, "The file has changed", &message);
    }

    /// What became of a save: closes if that was waiting for it, or asks.
    fn saved(
        &mut self,
        ui: &mut Ui<MapWindowMsg>,
        result: std::result::Result<(), EditorError>,
        closing: bool,
    ) {
        match result {
            Ok(()) if closing => {
                self.dirty.set(false);
                ui.close();
            }
            Ok(()) => {
                self.view.sync(ui);
                self.follow_changes(ui);
            }
            Err(error) => {
                self.view.sync(ui);
                if self.view.take_conflict() {
                    self.ask_changed(ui, closing);
                } else if closing {
                    let message = error.to_string();
                    self.ask(ui, Question::Failed, "Could not save", &message);
                }
                // Otherwise the status bar says so, and nothing closes.
            }
        }
    }

    fn answer(&mut self, ui: &mut Ui<MapWindowMsg>, action: TaskDialogAction) {
        let Some((question, prompt)) = self.prompt.take() else {
            return;
        };
        prompt.close();
        match (question, action) {
            (_, TaskDialogAction::Cancel) => {}
            (Question::Unsaved | Question::Failed, TaskDialogAction::Command(0)) => {
                let result = self.view.save();
                self.saved(ui, result, true);
            }
            (Question::Unsaved | Question::Failed, _) => {
                self.dirty.set(false);
                ui.close();
            }
            (Question::Changed { closing }, TaskDialogAction::Command(0)) => {
                let result = self.view.overwrite();
                self.saved(ui, result, closing);
            }
            (Question::Changed { .. }, _) => {
                // A failure is shown in the status bar.
                let _ = self.view.reload(ui);
                self.follow_changes(ui);
            }
        }
    }
}

impl App for MapWindow {
    type Msg = MapWindowMsg;

    fn update(&mut self, msg: MapWindowMsg, ui: &mut Ui<MapWindowMsg>) {
        if self.prompt.is_some() {
            if let MapWindowMsg::Answer(action) = msg {
                self.answer(ui, action);
            }
            return;
        }
        match msg {
            // Letters, arrows and Delete are for the text being typed.
            MapWindowMsg::Shortcut(MapMsg::Tool(_) | MapMsg::Thing(_))
                if self.view.is_typing(ui) => {}
            MapWindowMsg::View(msg) | MapWindowMsg::Shortcut(msg) => {
                self.view.update(msg, ui);
                self.follow_changes(ui);
                if self.view.take_conflict() {
                    self.ask_changed(ui, false);
                }
            }
            MapWindowMsg::CheckFile => {
                self.view.check_file(ui);
                self.follow_changes(ui);
            }
            MapWindowMsg::Close => {
                self.view.finish_typing(ui);
                if self.view.has_unsaved_changes() {
                    let message = format!("{} has unsaved changes.", self.name);
                    self.ask(ui, Question::Unsaved, "Save changes?", &message);
                } else {
                    ui.close();
                }
            }
            MapWindowMsg::Answer(_) => {}
        }
    }
}

impl Editor for MapWindow {
    fn dirty_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.dirty)
    }

    fn close_message() -> MapWindowMsg {
        MapWindowMsg::Close
    }

    fn line_message(line: usize) -> Option<MapWindowMsg> {
        Some(MapWindowMsg::View(MapMsg::ShowLine(line)))
    }

    fn reload_message() -> Option<MapWindowMsg> {
        Some(MapWindowMsg::View(MapMsg::ReloadTiles))
    }
}

/// Opens the map at `path` of the project at `project_root` in a window of its
/// own. After each save `on_saved` is told the path.
pub fn open_map<M: 'static>(
    ui: &Ui<M>,
    project_root: impl Into<PathBuf>,
    path: impl Into<PathBuf>,
    on_saved: impl Fn(&Path) + 'static,
) -> std::result::Result<EditorWindow, EditorError> {
    let path = path.into();
    let file = MapFile::load(project_root, path.clone())?;
    let title = format!("{} - Map", file.name());
    let spec = PlatformSpec::new(title).size(Dip(SIZE.0), Dip(SIZE.1));
    open_editor(ui, spec, path, move |child| {
        MapWindow::build(child, file, on_saved).map_err(EditorError::other)
    })
}
