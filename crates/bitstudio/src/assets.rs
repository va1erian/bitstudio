//! The seam to the editors of pictures, maps, levels and meshes, and to what shows figures.

use crate::model::files::FileKind;
use crate::ui::Msg;
use bitstudio_editors::{Asset, EditorWindow, OnMove};
use rivet_project::Target;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xui::Ui;

/// A picture, map, level or mesh to edit, or a figure to look at.
#[derive(Clone)]
pub struct AssetFile {
    /// The project's folder.
    pub project: PathBuf,
    /// The file's path from the project's folder, with `/`.
    pub name: String,
    /// The machine the user builds for.
    pub target: Target,
    /// Call this after writing the file, from any thread: the IDE reads the
    /// project again and rechecks it.
    pub saved: Arc<dyn Fn() + Send + Sync>,
}

impl AssetFile {
    /// Reads the file, to be shown in the editor for its kind.
    ///
    /// # Errors
    ///
    /// A message for people when the editor cannot open the file.
    pub fn open(self) -> Result<Asset, String> {
        let AssetFile {
            project,
            name,
            target,
            saved,
        } = self;
        let path = project.join(&name);
        let saved = move |_: &Path| saved();
        let asset = match FileKind::of(&name) {
            FileKind::Map => Asset::map(project, path, saved),
            FileKind::Level => Asset::level(project, path, saved),
            FileKind::Mesh => Asset::mesh(project, path, saved),
            // Nothing is changed there, and so nothing is saved.
            FileKind::Figure => Asset::figure(project, path),
            FileKind::Picture | FileKind::Wave | FileKind::Text => {
                Asset::picture(path, target, saved)
            }
        };
        asset.map_err(|error| error.to_string())
    }
}

/// The editors that were moved out of their tab to a window.
pub trait AssetEditors {
    /// Goes on with a file in a window. `on_move` is told when the user wants
    /// it back in a tab.
    ///
    /// # Errors
    ///
    /// A message for people when there is no window; `asset` then still has
    /// everything it had.
    fn show(&mut self, ui: &Ui<Msg>, asset: &Asset, on_move: OnMove) -> Result<(), String>;

    /// Shows what is on `line` of the file at `path`, counting from 1, in the
    /// window that it is open in.
    fn show_line(&self, path: &Path, line: usize);

    /// Asked before the project or the program is closed: every editor with
    /// unsaved changes or layers is told to close, which lets it ask its user.
    /// True when there was one, and the IDE then stays as it is.
    fn close_unsaved(&mut self) -> bool;

    /// Whether a window shows the file at `path`, or one in that folder.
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
    fn show(&mut self, ui: &Ui<Msg>, asset: &Asset, on_move: OnMove) -> Result<(), String> {
        self.windows.retain(EditorWindow::is_open);
        let window = asset.in_window(ui, on_move);
        self.windows.push(window.map_err(|e| e.to_string())?);
        Ok(())
    }

    fn show_line(&self, path: &Path, line: usize) {
        let windows = self.windows.iter().filter(|w| w.path() == path);
        windows.for_each(|window| window.show_line(line));
    }

    fn close_unsaved(&mut self) -> bool {
        let loses = |w: &&EditorWindow| w.has_unsaved_changes() || w.has_layers();
        let unsaved = self.windows.iter().filter(loses);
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
