//! The seam to the editors of pictures and maps.

use crate::ui::Msg;
use bitstudio_editors::{EditorError, EditorWindow};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xui::Ui;

/// A picture or map to edit.
#[derive(Clone)]
pub struct AssetFile {
    /// The project's folder.
    pub project: PathBuf,
    /// The file's path from the project's folder, with `/`.
    pub name: String,
    /// Call this after writing the file, from any thread: the IDE reads the
    /// project again and rechecks it.
    pub saved: Arc<dyn Fn() + Send + Sync>,
}

/// Opens the editors of pictures and maps. An editor is free to open its own
/// window on `ui`.
pub trait AssetEditors {
    /// Edits a PNG picture.
    ///
    /// # Errors
    ///
    /// A message for people when the editor cannot open the file.
    fn open_picture(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String>;

    /// Edits a `.map` file.
    ///
    /// # Errors
    ///
    /// A message for people when the editor cannot open the file.
    fn open_map(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String>;

    /// Asked before the project or the program is closed: every editor with
    /// unsaved changes is told to close, which lets it ask its user. True when
    /// there was one, and the IDE then stays as it is.
    fn close_unsaved(&mut self) -> bool;

    /// Whether a window is editing the file at `path`, or one in that folder.
    fn is_open(&self, path: &Path) -> bool;

    /// Told after any editor wrote a file: maps show pictures that may be new.
    fn reload_assets(&mut self);
}

/// The editors of `bitstudio-editors`, each file in a window of its own.
#[derive(Default)]
pub struct EditorWindows {
    windows: Vec<EditorWindow>,
}

impl EditorWindows {
    /// Keeps a window that `open` makes, unless one already has the file.
    fn open(
        &mut self,
        file: AssetFile,
        open: impl FnOnce(PathBuf, PathBuf, OnSaved) -> Result<EditorWindow, EditorError>,
    ) -> Result<(), String> {
        self.windows.retain(EditorWindow::is_open);
        let path = file.project.join(&file.name);
        if self.windows.iter().any(|window| window.path() == path) {
            return Err(format!("{} is already open in its own window.", file.name));
        }
        let saved = file.saved;
        let window = open(file.project, path, Box::new(move |_| saved()));
        self.windows.push(window.map_err(|e| e.to_string())?);
        Ok(())
    }
}

/// What an editor calls with the file's path after writing it.
type OnSaved = Box<dyn Fn(&Path)>;

impl AssetEditors for EditorWindows {
    fn open_picture(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        self.open(file, |_, path, saved| {
            bitstudio_editors::open_picture(ui, path, saved)
        })
    }

    fn open_map(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        self.open(file, |project, path, saved| {
            bitstudio_editors::open_map(ui, project, path, saved)
        })
    }

    fn close_unsaved(&mut self) -> bool {
        let unsaved = self.windows.iter().filter(|w| w.has_unsaved_changes());
        unsaved.inspect(|window| window.request_close()).count() > 0
    }

    fn is_open(&self, path: &Path) -> bool {
        let mut open = self.windows.iter().filter(|w| w.is_open());
        open.any(|window| window.path().starts_with(path))
    }

    fn reload_assets(&mut self) {
        self.windows.iter().for_each(EditorWindow::reload_assets);
    }
}
