//! The error every import step reports.

use std::fmt;

/// Why a graphic or map cannot be used, as a sentence for the person who made
/// it. Errors from map files start with the line number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetError {
    message: String,
    asset: Option<String>,
}

impl AssetError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        AssetError {
            message: message.into(),
            asset: None,
        }
    }

    /// An error of the asset with this name, found when all of them are laid out.
    pub(crate) fn about(self, asset: &str) -> Self {
        AssetError {
            asset: Some(asset.to_string()),
            ..self
        }
    }

    /// The name of the asset that it is about, if it was only found when all of them were
    /// laid out.
    pub fn asset(&self) -> Option<&str> {
        self.asset.as_deref()
    }

    /// An error found on line `line` (counted from 1) of a text file.
    pub(crate) fn at_line(line: usize, message: impl fmt::Display) -> Self {
        AssetError::new(format!("line {line}: {message}"))
    }
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AssetError {}
