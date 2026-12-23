//! The error every import step reports.

use std::fmt;

/// Why a graphic or map cannot be used, as a sentence for the person who made
/// it. Errors from map files start with the line number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetError(String);

impl AssetError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        AssetError(message.into())
    }

    /// An error found on line `line` (counted from 1) of a text file.
    pub(crate) fn at_line(line: usize, message: impl fmt::Display) -> Self {
        AssetError(format!("line {line}: {message}"))
    }
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AssetError {}
