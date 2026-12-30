//! The mesh editor in a window of its own or in a tab.

use std::path::Path;

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::backend::WidgetId;
use xui_core::message::{Key, Modifiers};

use super::file::MeshFile;
use super::view::{MeshMsg, MeshView, MeshWork, mesh_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg};
use crate::{EditorCommand, EditorError};

/// The messages of a mesh editor window.
pub type MeshWindowMsg = WindowMsg<MeshMsg>;

/// The app of a mesh editor. An [`Asset`](crate::Asset) makes one in a window or in a tab;
/// [`build`](FileWindow::build) makes one for a window the host already has.
pub type MeshWindow = FileWindow<MeshView>;

impl FileView for MeshView {
    type File = MeshFile;
    type Work = MeshWork;
    type Msg = MeshMsg;

    const KIND: &'static str = "Mesh";
    const RELOAD: MeshMsg = MeshMsg::Reload;
    const SAVE: MeshMsg = MeshMsg::Save;

    fn begin(file: MeshFile, on_saved: impl Fn(&Path) + 'static) -> MeshWork {
        MeshWork::new(file, on_saved)
    }

    fn open(
        work: MeshWork,
        _dpi: u32,
        corner: Option<Layout<MeshWindowMsg>>,
    ) -> (Self, Layout<MeshWindowMsg>) {
        MeshView::new(work, corner)
    }

    fn path(&self) -> &Path {
        self.file.path()
    }

    fn canvas(&self) -> Option<WidgetId> {
        Some(self.handles.canvas.try_get()?.id())
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<MeshMsg> {
        mesh_shortcut(key, modifiers)
    }

    fn takes_key(&self, msg: MeshMsg, ui: &Ui<MeshWindowMsg>) -> bool {
        self.uses_key(msg, ui)
    }

    fn command(command: EditorCommand) -> Option<MeshMsg> {
        match command {
            EditorCommand::Undo => Some(MeshMsg::Undo),
            EditorCommand::Redo => Some(MeshMsg::Redo),
            EditorCommand::SelectAll => Some(MeshMsg::All),
            _ => None,
        }
    }

    fn show_line(line: usize) -> MeshMsg {
        MeshMsg::ShowLine(line)
    }

    fn update(&mut self, msg: MeshMsg, ui: &Ui<MeshWindowMsg>) {
        self.act_on(msg, ui);
        self.show_all(ui);
    }

    fn sync(&mut self, ui: &Ui<MeshWindowMsg>) {
        self.show_all(ui);
    }

    fn has_unsaved_changes(&self) -> bool {
        self.state.borrow().editor.document.is_dirty()
    }

    fn finish_typing(&self, ui: &Ui<MeshWindowMsg>) {
        self.take_typed(ui);
    }

    fn let_go(&self) {
        self.state.borrow_mut().rest();
    }

    fn save(&mut self) -> Result<(), EditorError> {
        self.save_checked()
    }

    fn overwrite(&mut self) -> Result<(), EditorError> {
        self.write()
    }

    fn take_conflict(&mut self) -> bool {
        self.file.take_conflict()
    }

    fn reload(&mut self, ui: &Ui<MeshWindowMsg>) -> Result<(), EditorError> {
        let outcome = self.read_again();
        self.show_all(ui);
        outcome
    }

    fn check_file(&mut self, ui: &Ui<MeshWindowMsg>) {
        if self.take_up_changes(ui) {
            self.show_all(ui);
        }
    }
}
