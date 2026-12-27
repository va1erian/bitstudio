//! The map editor in a window of its own.

use std::path::{Path, PathBuf};

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::message::{Key, Modifiers};

use super::file::MapFile;
use super::view::{MapMsg, MapView, map_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg, open_file};
use crate::{EditorError, EditorWindow};

/// The messages of a map editor window.
pub type MapWindowMsg = WindowMsg<MapMsg>;

/// The app of a map editor window. [`open_map`] makes one in a secondary
/// window; [`build`](FileWindow::build) makes one for a window the host already has.
pub type MapWindow = FileWindow<MapView<MapWindowMsg>>;

impl FileView for MapView<MapWindowMsg> {
    type File = MapFile;
    type Msg = MapMsg;

    const KIND: &'static str = "Map";
    const RELOAD: MapMsg = MapMsg::ReloadTiles;

    fn path(file: &MapFile) -> &Path {
        &file.path
    }

    fn open(
        file: MapFile,
        dpi: u32,
        on_saved: impl Fn(&Path) + 'static,
    ) -> (Self, Layout<MapWindowMsg>) {
        MapView::new(file, dpi, on_saved, WindowMsg::View)
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<MapMsg> {
        map_shortcut(key, modifiers)
    }

    fn also_types(msg: MapMsg) -> bool {
        matches!(msg, MapMsg::Tool(_) | MapMsg::Thing(_))
    }

    fn show_line(line: usize) -> MapMsg {
        MapMsg::ShowLine(line)
    }

    fn update(&mut self, msg: MapMsg, ui: &Ui<MapWindowMsg>) {
        MapView::update(self, msg, ui);
    }

    fn sync(&mut self, ui: &Ui<MapWindowMsg>) {
        MapView::sync(self, ui);
    }

    fn has_unsaved_changes(&self) -> bool {
        MapView::has_unsaved_changes(self)
    }

    fn is_typing(&self, ui: &Ui<MapWindowMsg>) -> bool {
        MapView::is_typing(self, ui)
    }

    fn finish_typing(&self, ui: &Ui<MapWindowMsg>) {
        MapView::finish_typing(self, ui);
    }

    fn save(&mut self) -> Result<(), EditorError> {
        MapView::save(self)
    }

    fn overwrite(&mut self) -> Result<(), EditorError> {
        MapView::overwrite(self)
    }

    fn take_conflict(&mut self) -> bool {
        MapView::take_conflict(self)
    }

    fn reload(&mut self, ui: &Ui<MapWindowMsg>) -> Result<(), EditorError> {
        MapView::reload(self, ui)
    }

    fn check_file(&mut self, ui: &Ui<MapWindowMsg>) {
        MapView::check_file(self, ui);
    }
}

/// Opens the map at `path` of the project at `project_root` in a window of its
/// own. After each save `on_saved` is told the path.
pub fn open_map<M: 'static>(
    ui: &Ui<M>,
    project_root: impl Into<PathBuf>,
    path: impl Into<PathBuf>,
    on_saved: impl Fn(&Path) + 'static,
) -> Result<EditorWindow, EditorError> {
    let file = MapFile::load(project_root, path)?;
    open_file::<_, MapView<MapWindowMsg>>(ui, file, on_saved)
}
