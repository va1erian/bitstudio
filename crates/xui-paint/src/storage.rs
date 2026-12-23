//! The persistence seam.
//!
//! The editor never calls a filesystem itself: it hands bytes to its
//! [`Storage`] and asks for them back. A failing save or load is reported in the
//! status bar and never panics.

use std::path::{Path, PathBuf};

/// Where a paint document is saved and loaded.
pub trait Storage {
    /// Writes `bytes`. An error is a short, human-readable message.
    fn save(&self, bytes: &[u8]) -> Result<(), String>;

    /// Reads the last saved bytes, or `None` when nothing is stored or the
    /// read failed.
    fn load(&self) -> Option<Vec<u8>>;

    /// Writes `bytes` to a caller-chosen `path` (the Save As seam). The default
    /// is unsupported, so a path-less store never sees a path.
    fn save_to(&self, _path: &Path, _bytes: &[u8]) -> Result<(), String> {
        Err("unsupported".to_string())
    }

    /// Reads the bytes at a caller-chosen `path` (the Open seam), or `None` on
    /// any failure.
    fn load_from(&self, _path: &Path) -> Option<Vec<u8>> {
        None
    }

    /// Whether [`save_to`](Storage::save_to)/[`load_from`](Storage::load_from)
    /// work, i.e. whether file dialogs make sense for this store.
    fn supports_paths(&self) -> bool {
        false
    }

    /// The path [`save`](Storage::save)/[`load`](Storage::load) act on, if the
    /// store has one; a start-up load uses it as the document's path.
    fn default_path(&self) -> Option<PathBuf> {
        None
    }
}
