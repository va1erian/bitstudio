//! Where the picture editor saves: always the file it was opened from.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_paint::Storage;

use crate::project::write_atomic;

/// The hook told about each save.
pub(super) type OnSaved = Rc<dyn Fn(&Path)>;

/// One PNG file.
pub(super) struct FileStorage {
    path: PathBuf,
    on_saved: OnSaved,
    /// The picture as it is in the file, encoded by the editor's own encoder
    /// so that the current picture can be compared with it.
    saved: RefCell<Vec<u8>>,
}

impl FileStorage {
    pub(super) fn new(path: PathBuf, on_saved: OnSaved) -> FileStorage {
        FileStorage {
            path,
            on_saved,
            saved: RefCell::default(),
        }
    }

    /// Whether `encoded` differs from what the file holds.
    pub(super) fn differs(&self, encoded: &[u8]) -> bool {
        *self.saved.borrow() != encoded
    }

    /// Records that the file holds `encoded`.
    pub(super) fn set_saved(&self, encoded: Vec<u8>) {
        *self.saved.borrow_mut() = encoded;
    }
}

impl Storage for FileStorage {
    fn save(&self, bytes: &[u8]) -> Result<(), String> {
        write_atomic(&self.path, bytes).map_err(|error| error.to_string())?;
        self.set_saved(bytes.to_vec());
        (self.on_saved)(&self.path);
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        std::fs::read(&self.path).ok()
    }

    fn available(&self) -> bool {
        true
    }

    fn default_path(&self) -> Option<PathBuf> {
        Some(self.path.clone())
    }
}
