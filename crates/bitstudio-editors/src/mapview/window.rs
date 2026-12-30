//! The map editor in a window of its own or in a tab.

use std::path::Path;

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::backend::WidgetId;
use xui_core::message::{Key, Modifiers};

use super::file::MapFile;
use super::view::{MapMsg, MapView, MapWork, map_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg};
use crate::{EditorCommand, EditorError};

/// The messages of a map editor window.
pub type MapWindowMsg = WindowMsg<MapMsg>;

/// The app of a map editor. An [`Asset`](crate::Asset) makes one in a window or in a tab;
/// [`build`](FileWindow::build) makes one for a window the host already has.
pub type MapWindow = FileWindow<MapView<MapWindowMsg>>;

impl FileView for MapView<MapWindowMsg> {
    type File = MapFile;
    type Work = MapWork;
    type Msg = MapMsg;

    const KIND: &'static str = "Map";
    const RELOAD: MapMsg = MapMsg::ReloadTiles;
    const SAVE: MapMsg = MapMsg::Save;

    fn begin(file: MapFile, on_saved: impl Fn(&Path) + 'static) -> MapWork {
        MapWork::new(file, on_saved)
    }

    fn open(
        work: MapWork,
        dpi: u32,
        corner: Option<Layout<MapWindowMsg>>,
    ) -> (Self, Layout<MapWindowMsg>) {
        MapView::new(work, dpi, corner, WindowMsg::View)
    }

    fn path(&self) -> &Path {
        self.file.path()
    }

    fn canvas(&self) -> Option<WidgetId> {
        Some(self.handles.canvas.try_get()?.id())
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<MapMsg> {
        map_shortcut(key, modifiers)
    }

    fn takes_key(&self, msg: MapMsg, ui: &Ui<MapWindowMsg>) -> bool {
        matches!(msg, MapMsg::Tool(_) | MapMsg::Thing(_)) && self.is_typing(ui)
    }

    fn command(command: EditorCommand) -> Option<MapMsg> {
        match command {
            EditorCommand::Undo => Some(MapMsg::Undo),
            EditorCommand::Redo => Some(MapMsg::Redo),
            _ => None,
        }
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

    fn finish_typing(&self, ui: &Ui<MapWindowMsg>) {
        MapView::finish_typing(self, ui);
    }

    fn let_go(&self) {
        self.state.borrow_mut().rest();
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
