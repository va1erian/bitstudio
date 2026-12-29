//! The seam to the editors of pictures, maps and levels, and to what shows figures.

use crate::model::files::FileKind;
use crate::ui::Msg;
use bitstudio_editors::{EditorWindow, OnMove, Picture};
use rivet_project::Target;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xui::Ui;

/// A picture, map or level to edit, or a figure to look at.
#[derive(Clone)]
pub struct AssetFile {
    /// The project's folder.
    pub project: PathBuf,
    /// The file's path from the project's folder, with `/`.
    pub name: String,
    /// The machine the user builds for.
    pub target: Target,
    /// The line of the file to show, counting from 1, when a problem leads
    /// there.
    pub line: Option<usize>,
    /// Call this after writing the file, from any thread: the IDE reads the
    /// project again and rechecks it.
    pub saved: Arc<dyn Fn() + Send + Sync>,
}

/// The editors that have windows of their own: every map, level and
/// figure, and the pictures moved out of their tab.
pub trait AssetEditors {
    /// Goes on editing a picture in a window. `on_move` is told when the user
    /// wants it back in a tab.
    ///
    /// # Errors
    ///
    /// A message for people when there is no window; `picture` then still has
    /// everything it had.
    fn show_picture(
        &mut self,
        ui: &Ui<Msg>,
        picture: &Picture,
        on_move: OnMove,
    ) -> Result<(), String>;

    /// Edits a map or a level, or shows a figure.
    ///
    /// # Errors
    ///
    /// A message for people when the editor cannot open the file.
    fn open_window(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String>;

    /// Asked before the project or the program is closed: every editor with
    /// unsaved changes is told to close, which lets it ask its user. True when
    /// there was one, and the IDE then stays as it is.
    fn close_unsaved(&mut self) -> bool;

    /// Whether a window is editing the file at `path`, or one in that folder.
    fn is_open(&self, path: &Path) -> bool;

    /// Told after any editor wrote a file: maps and levels show pictures and meshes that may be new,
    /// and things that code declares.
    fn reload_assets(&mut self);
}

/// The windows of `bitstudio-editors`.
#[derive(Default)]
pub struct EditorWindows {
    windows: Vec<EditorWindow>,
}

impl AssetEditors for EditorWindows {
    fn show_picture(
        &mut self,
        ui: &Ui<Msg>,
        picture: &Picture,
        on_move: OnMove,
    ) -> Result<(), String> {
        self.windows.retain(EditorWindow::is_open);
        let window = picture.in_window(ui, on_move);
        self.windows.push(window.map_err(|e| e.to_string())?);
        Ok(())
    }

    fn open_window(&mut self, ui: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        self.windows.retain(EditorWindow::is_open);
        let path = file.project.join(&file.name);
        if let Some(window) = self.windows.iter().find(|w| w.path() == path) {
            let Some(line) = file.line else {
                return Err(format!("{} is already open in its own window.", file.name));
            };
            window.show_line(line);
            return Ok(());
        }
        let saved = file.saved;
        let saved = move |_: &Path| saved();
        let window = match FileKind::of(&file.name) {
            FileKind::Level => bitstudio_editors::open_level(ui, file.project, path, saved),
            FileKind::Mesh => bitstudio_editors::open_mesh(ui, file.project, path, saved),
            // Nothing is changed there, and so nothing is saved.
            FileKind::Figure => bitstudio_editors::open_figure(ui, file.project, path),
            _ => bitstudio_editors::open_map(ui, file.project, path, saved),
        };
        let window = window.map_err(|e| e.to_string())?;
        if let Some(line) = file.line {
            window.show_line(line);
        }
        self.windows.push(window);
        Ok(())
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
