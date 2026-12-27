//! The level editor in a window of its own.

use std::path::{Path, PathBuf};

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::message::{Key, Modifiers};

use super::file::LevelFile;
use super::view::{LevelMsg, LevelView, level_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg, open_file};
use crate::{EditorError, EditorWindow};

/// The messages of a level editor window.
pub type LevelWindowMsg = WindowMsg<LevelMsg>;

/// The app of a level editor window. [`open_level`] makes one in a secondary window;
/// [`build`](FileWindow::build) makes one for a window the host already has.
pub type LevelWindow = FileWindow<LevelView<LevelWindowMsg>>;

impl FileView for LevelView<LevelWindowMsg> {
    type File = LevelFile;
    type Msg = LevelMsg;

    const KIND: &'static str = "Level";
    const RELOAD: LevelMsg = LevelMsg::Reload;

    fn path(file: &LevelFile) -> &Path {
        &file.path
    }

    fn open(
        file: LevelFile,
        _dpi: u32,
        on_saved: impl Fn(&Path) + 'static,
    ) -> (Self, Layout<LevelWindowMsg>) {
        LevelView::new(file, on_saved, WindowMsg::View)
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<LevelMsg> {
        level_shortcut(key, modifiers)
    }

    fn also_types(msg: LevelMsg) -> bool {
        !matches!(msg, LevelMsg::Save | LevelMsg::Undo | LevelMsg::Redo)
    }

    fn show_line(line: usize) -> LevelMsg {
        LevelMsg::ShowLine(line)
    }

    fn update(&mut self, msg: LevelMsg, ui: &Ui<LevelWindowMsg>) {
        LevelView::update(self, msg, ui);
    }

    fn sync(&mut self, ui: &Ui<LevelWindowMsg>) {
        LevelView::sync(self, ui);
    }

    fn has_unsaved_changes(&self) -> bool {
        LevelView::has_unsaved_changes(self)
    }

    fn is_typing(&self, ui: &Ui<LevelWindowMsg>) -> bool {
        LevelView::is_typing(self, ui)
    }

    fn finish_typing(&self, ui: &Ui<LevelWindowMsg>) {
        LevelView::finish_typing(self, ui);
    }

    fn save(&mut self) -> Result<(), EditorError> {
        LevelView::save(self)
    }

    fn overwrite(&mut self) -> Result<(), EditorError> {
        LevelView::overwrite(self)
    }

    fn take_conflict(&mut self) -> bool {
        LevelView::take_conflict(self)
    }

    fn reload(&mut self, ui: &Ui<LevelWindowMsg>) -> Result<(), EditorError> {
        LevelView::reload(self, ui)
    }

    fn check_file(&mut self, ui: &Ui<LevelWindowMsg>) {
        LevelView::check_file(self, ui);
    }
}

/// Opens the level at `path` of the project at `project_root` in a window of its own. After
/// each save `on_saved` is told the path.
///
/// # Errors
///
/// The file cannot be read, or is not a level, or there can be no window.
pub fn open_level<M: 'static>(
    ui: &Ui<M>,
    project_root: impl Into<PathBuf>,
    path: impl Into<PathBuf>,
    on_saved: impl Fn(&Path) + 'static,
) -> Result<EditorWindow, EditorError> {
    let file = LevelFile::load(project_root, path)?;
    open_file::<_, LevelView<LevelWindowMsg>>(ui, file, on_saved)
}
