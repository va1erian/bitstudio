//! The one error an editor can report when it is opened or saves.

use std::fmt;
use std::path::Path;

/// Why a file could not be opened, created or saved. Its `Display` text names
/// the file and is fit to show to the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorError(String);

impl EditorError {
    /// An error about `path`.
    pub(crate) fn file(path: &Path, what: impl fmt::Display) -> EditorError {
        EditorError(format!("{}: {what}", path.display()))
    }

    /// An error that is not about one file.
    pub(crate) fn other(what: impl fmt::Display) -> EditorError {
        EditorError(what.to_string())
    }
}

impl fmt::Display for EditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EditorError {}
