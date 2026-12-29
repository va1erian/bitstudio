//! The mesh editor in a window of its own.

use std::path::{Path, PathBuf};

use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::message::{Key, Modifiers};

use super::file::MeshFile;
use super::view::{MeshMsg, MeshView, mesh_shortcut};
use crate::file_window::{FileView, FileWindow, WindowMsg, open_file};
use crate::{EditorError, EditorWindow};

/// The messages of a mesh editor window.
pub type MeshWindowMsg = WindowMsg<MeshMsg>;

/// The app of a mesh editor window. [`open_mesh`] makes one in a secondary window;
/// [`build`](FileWindow::build) makes one for a window the host already has.
pub type MeshWindow = FileWindow<MeshView>;

impl FileView for MeshView {
    type File = MeshFile;
    type Msg = MeshMsg;

    const KIND: &'static str = "Mesh";
    const RELOAD: MeshMsg = MeshMsg::Reload;

    fn path(file: &MeshFile) -> &Path {
        &file.path
    }

    fn open(
        file: MeshFile,
        _dpi: u32,
        on_saved: impl Fn(&Path) + 'static,
    ) -> (Self, Layout<MeshWindowMsg>) {
        MeshView::new(file, on_saved)
    }

    fn shortcut(key: Key, modifiers: Modifiers) -> Option<MeshMsg> {
        mesh_shortcut(key, modifiers)
    }

    fn takes_key(&self, msg: MeshMsg, ui: &Ui<MeshWindowMsg>) -> bool {
        self.uses_key(msg, ui)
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

/// Opens the mesh at `path` of the project at `project_root` in a window of its own. After
/// each save `on_saved` is told the path.
///
/// # Errors
///
/// The file cannot be read, or is not a mesh, or there can be no window.
pub fn open_mesh<M: 'static>(
    ui: &Ui<M>,
    project_root: impl Into<PathBuf>,
    path: impl Into<PathBuf>,
    on_saved: impl Fn(&Path) + 'static,
) -> Result<EditorWindow, EditorError> {
    let file = MeshFile::load(project_root, path)?;
    open_file::<_, MeshView>(ui, file, on_saved)
}
