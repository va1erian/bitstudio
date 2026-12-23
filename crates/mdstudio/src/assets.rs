//! The seam to the editors of pictures and maps.

use crate::ui::Msg;
use std::path::PathBuf;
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
    fn close_unsaved(&mut self) -> bool {
        false
    }
}

/// Stands in while there are no editors: every file is answered with a message.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEditors;

impl AssetEditors for NoEditors {
    fn open_picture(&mut self, _ui: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        Err(format!(
            "This build has no picture editor, so {} cannot be edited here.",
            file.name
        ))
    }

    fn open_map(&mut self, _ui: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        Err(format!(
            "This build has no map editor, so {} cannot be edited here.",
            file.name
        ))
    }
}
