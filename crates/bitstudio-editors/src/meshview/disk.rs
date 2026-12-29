//! Writing the mesh and reading it again, without destroying what another program wrote to
//! the file in the meantime.

use rivet_space::{Draft, Face, Mesh};
use xui_core::app::Ui;

use super::file::read;
use super::view::MeshView;
use super::window::MeshWindowMsg;
use crate::EditorError;
use crate::mesh::{Kind, One};

impl MeshView {
    /// Writes the file and tells the save hook. The failure is also shown in the status bar.
    /// A file that changed since it was read or written here is left alone.
    pub(super) fn save_checked(&mut self) -> Result<(), EditorError> {
        let checked = self.file.check();
        self.told("Save failed", checked)?;
        self.write()
    }

    /// Writes the file whatever it holds now.
    pub(super) fn write(&mut self) -> Result<(), EditorError> {
        let text = self.state.borrow().editor.document.now().to_text();
        let written = self.file.write(text);
        self.told("Save failed", written)?;
        {
            let mut state = self.state.borrow_mut();
            state.editor.document.mark_saved();
            state.message = Some("Saved".to_owned());
        }
        self.file.tell_saved();
        Ok(())
    }

    /// Shows a failure in the status bar, too.
    fn told(&self, what: &str, outcome: Result<(), EditorError>) -> Result<(), EditorError> {
        outcome.inspect_err(|error| {
            self.state.borrow_mut().message = Some(format!("{what}: {error}"));
        })
    }

    /// Takes up the file as it is now, giving up the changes made here and their history. A
    /// file that cannot be read leaves everything as it was.
    pub(super) fn read_again(&mut self) -> Result<(), EditorError> {
        let outcome = read(self.file.path()).map(|(disk, draft)| self.adopt(disk, draft));
        self.told("Reload failed", outcome)
    }

    /// Reads the mesh again if another program changed its file and nothing here would be
    /// lost. True when it was read.
    ///
    /// Unsaved changes and a drag keep the mesh as it is; saving then asks what to do. A file
    /// that is gone or cannot be read is left for later, as another program may still be
    /// writing it.
    pub(super) fn take_up_changes(&mut self, ui: &Ui<MeshWindowMsg>) -> bool {
        if self.state.borrow().is_held() {
            return false;
        }
        let Ok((disk, draft)) = read(self.file.path()) else {
            return false;
        };
        let is_dirty = |view: &MeshView| view.state.borrow().editor.document.is_dirty();
        if self.file.is(&disk) || is_dirty(self) {
            return false;
        }
        // A number typed and not yet taken is a change like any other.
        self.take_typed(ui);
        if is_dirty(self) {
            return false;
        }
        // What is typed next must not go to whatever the fields then show.
        if self.is_typing(ui) {
            self.focus_canvas(ui);
        }
        self.adopt(disk, draft);
        let message = "Read again: the file changed".to_owned();
        self.state.borrow_mut().message.get_or_insert(message);
        true
    }

    /// Edits `draft`, read from `disk`, from now on. The history goes: undoing into the old
    /// mesh would save over what the other program did.
    fn adopt(&mut self, disk: Vec<u8>, draft: Draft) {
        self.file.read_as(disk);
        let mut state = self.state.borrow_mut();
        state.let_go();
        state.editor.adopt(draft);
        state.reload();
    }

    /// Chooses the face on a line of the file, counting from 1, and looks at it. The mesh may
    /// have changed since, so that the face is looked up in it as it is now.
    pub(super) fn go_to_line(&mut self, line: usize, ui: &Ui<MeshWindowMsg>) {
        self.take_up_changes(ui);
        let Ok((_, draft)) = read(self.file.path()) else {
            return;
        };
        let mut state = self.state.borrow_mut();
        let written = draft.mesh();
        let face = written.faces.iter().find(|face| face.line == line);
        let Some(there) = face.map(|face| outline(written, face)) else {
            return;
        };
        let mesh = state.editor.mesh();
        let same = |face: &Face| outline(mesh, face) == there;
        if let Some(number) = mesh.faces.iter().position(same) {
            state.editor.set_kind(Kind::Faces);
            state.editor.choose(Some(One::Face(number)), false);
            state.show();
            state.touch();
        }
    }
}

/// Where the corners of a face are.
fn outline(mesh: &Mesh, face: &Face) -> Vec<[i16; 3]> {
    let corners = face.corners.iter();
    corners.map(|corner| mesh.points[corner.point].at).collect()
}
