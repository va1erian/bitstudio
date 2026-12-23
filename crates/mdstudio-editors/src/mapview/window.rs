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

/// The messages of a map editor window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapWindowMsg {
    /// The editor's own.
    View(MapMsg),
    /// The window's close button.
    Close,
    /// The answer to "Save changes?": command 0 saves, 1 discards.
    Answer(TaskDialogAction),
}

/// The app of a map editor window. [`open_map`] makes one in a secondary
/// window; [`MapWindow::build`] makes one for a window the host already has.
pub struct MapWindow {
    view: MapView<MapWindowMsg>,
    prompt: Option<TaskDialog<MapWindowMsg>>,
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
        ui.on_key(|key, modifiers| map_shortcut(key, modifiers).map(MapWindowMsg::View));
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

    fn ask(&mut self, ui: &mut Ui<MapWindowMsg>, title: &str, message: &str, save: &str) {
        let dialog = TaskDialog::new(ui, title, message)
            .and_then(|dialog| dialog.icon(TaskDialogIcon::Warning).command(save))
            .and_then(|dialog| dialog.command("Don't Save"));
        match dialog {
            Ok(dialog) => {
                let dialog = dialog.on_action(|action| Some(MapWindowMsg::Answer(action)));
                dialog.open();
                self.prompt = Some(dialog);
            }
            // Without a way to ask, keeping the window open loses nothing.
            Err(error) => ui.set_window_title(&format!("{} - {error}", self.name)),
        }
    }

    fn answer(&mut self, ui: &mut Ui<MapWindowMsg>, action: TaskDialogAction) {
        if let Some(prompt) = self.prompt.take() {
            prompt.close();
        }
        match action {
            TaskDialogAction::Command(0) => match self.view.save() {
                Ok(()) => {
                    self.dirty.set(false);
                    ui.close();
                }
                Err(error) => {
                    self.view.sync(ui);
                    let message = error.to_string();
                    self.ask(ui, "Could not save", &message, "Try again");
                }
            },
            TaskDialogAction::Command(_) => {
                self.dirty.set(false);
                ui.close();
            }
            TaskDialogAction::Cancel => {}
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
            MapWindowMsg::View(msg) => {
                self.view.update(msg, ui);
                self.follow_changes(ui);
            }
            MapWindowMsg::Close => {
                if self.view.has_unsaved_changes() {
                    let message = format!("{} has unsaved changes.", self.name);
                    self.ask(ui, "Save changes?", &message, "Save");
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
