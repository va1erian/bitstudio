//! A mesh file and the project it belongs to.

use std::path::{Path, PathBuf};

use rivet_space::Draft;

use crate::EditorError;

/// A `.mesh` file read for editing.
#[derive(Debug)]
pub struct MeshFile {
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) draft: Draft,
    /// The file as it was read, to notice when another program writes it.
    pub(super) disk: Vec<u8>,
}

impl MeshFile {
    /// Reads the mesh at `path` in the project at `project_root`. Pictures that cannot be read
    /// are not an error, and neither are faces that could not be drawn: the editor shows them.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a mesh.
    pub fn load(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
    ) -> Result<MeshFile, EditorError> {
        let (root, path) = (project_root.into(), path.into());
        let (disk, draft) = read(&path)?;
        Ok(MeshFile {
            root,
            path,
            draft,
            disk,
        })
    }
}

/// Reads the mesh at `path`, with the bytes it was read from.
pub(super) fn read(path: &Path) -> Result<(Vec<u8>, Draft), EditorError> {
    let bytes = rivet_files::fs::read(path).map_err(|error| EditorError::file(path, error))?;
    let text = std::str::from_utf8(&bytes).map_err(|error| EditorError::file(path, error))?;
    let draft = Draft::parse(text).map_err(|error| EditorError::file(path, error))?;
    Ok((bytes, draft))
}
