#![forbid(unsafe_code)]

//! The optional persistence seam.
//!
//! The app never calls a filesystem directly: it asks its [`Storage`] whether it
//! is [`available`](Storage::available) and shows the Save/Open buttons only if
//! so. A failing save or load is reported in the status bar and never panics, so
//! the app works with nothing but [`MemoryStorage`].

use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// Where a paint document is saved and loaded.
pub trait Storage {
    /// Writes `bytes`. An error is a short, human-readable message.
    fn save(&self, bytes: &[u8]) -> Result<(), String>;

    /// Reads the last saved bytes, or `None` when nothing is stored or the
    /// read failed.
    fn load(&self) -> Option<Vec<u8>>;

    /// Whether Save/Open should be offered.
    fn available(&self) -> bool;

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

/// An in-memory store: no file, no environment, always available.
#[derive(Default)]
pub struct MemoryStorage {
    slot: RefCell<Option<Vec<u8>>>,
}

impl MemoryStorage {
    /// An empty in-memory store.
    pub fn new() -> MemoryStorage {
        MemoryStorage::default()
    }
}

impl Storage for MemoryStorage {
    fn save(&self, bytes: &[u8]) -> Result<(), String> {
        *self.slot.borrow_mut() = Some(bytes.to_vec());
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        self.slot.borrow().clone()
    }

    fn available(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_storage_round_trips() {
        let storage = MemoryStorage::new();
        assert!(storage.available());
        assert_eq!(storage.load(), None);
        storage.save(b"hello").unwrap();
        assert_eq!(storage.load().as_deref(), Some(b"hello".as_slice()));
    }
}
