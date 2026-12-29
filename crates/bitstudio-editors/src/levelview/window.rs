//! The level editor in a window of its own or in a tab.

use std::path::Path;

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::backend::WidgetId;
use xui_core::message::{Key, Modifiers};

use super::file::LevelFile;
use super::view::{LevelMsg, LevelView, LevelWork, level_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg};
use crate::{EditorCommand, EditorError};

/// The messages of a level editor window.
pub type LevelWindowMsg = WindowMsg<LevelMsg>;

/// The app of a level editor. An [`Asset`](crate::Asset) makes one in a window or in a tab;
/// [`build`](FileWindow::build) makes one for a window the host already has.
pub type LevelWindow = FileWindow<LevelView<LevelWindowMsg>>;

impl FileView for LevelView<LevelWindowMsg> {
    type File = LevelFile;
    type Work = LevelWork;
    type Msg = LevelMsg;

    const KIND: &'static str = "Level";
    const RELOAD: LevelMsg = LevelMsg::Reload;
    const SAVE: LevelMsg = LevelMsg::Save;

    fn begin(file: LevelFile, on_saved: impl Fn(&Path) + 'static) -> LevelWork {
        LevelWork::new(file, on_saved)
    }

    fn open(
        work: LevelWork,
        _dpi: u32,
        corner: Option<Layout<LevelWindowMsg>>,
    ) -> (Self, Layout<LevelWindowMsg>) {
        LevelView::new(work, corner, WindowMsg::View)
    }

    fn path(&self) -> &Path {
        self.file.path()
    }

    fn canvas(&self) -> Option<WidgetId> {
        Some(self.handles.canvas.try_get()?.id())
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<LevelMsg> {
        level_shortcut(key, modifiers)
    }

    fn takes_key(&self, msg: LevelMsg, ui: &Ui<LevelWindowMsg>) -> bool {
        LevelView::takes_key(self, msg, ui)
    }

    fn command(command: EditorCommand) -> Option<LevelMsg> {
        match command {
            EditorCommand::Undo => Some(LevelMsg::Undo),
            EditorCommand::Redo => Some(LevelMsg::Redo),
            _ => None,
        }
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

    fn finish_typing(&self, ui: &Ui<LevelWindowMsg>) {
        LevelView::finish_typing(self, ui);
    }

    fn let_go(&self) {
        self.state.borrow_mut().rest();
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
