//! A level file and the project it belongs to.

use std::path::{Path, PathBuf};

use rivet_space::Level;

use crate::EditorError;

/// A `.level` file read for editing.
#[derive(Debug)]
pub struct LevelFile {
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) level: Level,
    /// The file as it was read, to notice when another program writes it.
    pub(super) disk: Vec<u8>,
}

impl LevelFile {
    /// Reads the level at `path` in the project at `project_root`. Meshes that cannot be read
    /// are not an error: the editor shows where they are.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a level.
    pub fn load(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
    ) -> Result<LevelFile, EditorError> {
        let (root, path) = (project_root.into(), path.into());
        let (disk, level) = read(&path)?;
        Ok(LevelFile {
            root,
            path,
            level,
            disk,
        })
    }
}

/// Reads the level at `path`, with the bytes it was read from.
pub(super) fn read(path: &Path) -> Result<(Vec<u8>, Level), EditorError> {
    let bytes = rivet_files::fs::read(path).map_err(|error| EditorError::file(path, error))?;
    let text = std::str::from_utf8(&bytes).map_err(|error| EditorError::file(path, error))?;
    let level = Level::parse(text).map_err(|error| EditorError::file(path, error))?;
    Ok((bytes, level))
}
