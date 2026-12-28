//! Where the picture editor saves: always the file it was opened from.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_paint::Storage;

use crate::project::{changed_on_disk, write_atomic};

/// The hook told about each save.
pub(super) type OnSaved = Rc<dyn Fn(&Path)>;

/// One PNG file.
pub(super) struct FileStorage {
    path: PathBuf,
    on_saved: OnSaved,
    /// The picture as it is in the file, encoded by the editor's own encoder
    /// so that the current picture can be compared with it.
    saved: RefCell<Vec<u8>>,
    /// The file's own bytes as last read or written here, to notice when
    /// another program writes it.
    disk: RefCell<Vec<u8>>,
    /// Bytes read that the editor has not yet taken up as its picture.
    loading: RefCell<Option<Vec<u8>>>,
    /// Set when a save was refused because the file had changed.
    conflict: Cell<bool>,
    /// Lets the next save replace a changed file.
    force: Cell<bool>,
}

impl FileStorage {
    pub(super) fn new(path: PathBuf, on_saved: OnSaved) -> FileStorage {
        FileStorage {
            path,
            on_saved,
            saved: RefCell::default(),
            disk: RefCell::default(),
            loading: RefCell::default(),
            conflict: Cell::new(false),
            force: Cell::new(false),
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// The hook told about each save.
    pub(super) fn on_saved(&self) -> OnSaved {
        Rc::clone(&self.on_saved)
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

impl FileStorage {
    /// Records that the bytes last loaded became the picture. A load that
    /// failed to decode is not one the user has seen.
    pub(super) fn accept_loaded(&self) {
        if let Some(bytes) = self.loading.take() {
            *self.disk.borrow_mut() = bytes;
        }
    }

    /// Whether a save was refused since the last call.
    pub(super) fn take_conflict(&self) -> bool {
        self.conflict.take()
    }

    /// Lets the next save replace the file whatever it holds.
    pub(super) fn force_next(&self) {
        self.force.set(true);
    }

    pub(super) fn cancel_force(&self) {
        self.force.set(false);
    }
}

impl Storage for FileStorage {
    fn save(&self, bytes: &[u8]) -> Result<(), String> {
        let changed = !self.force.take()
            && changed_on_disk(&self.path, &self.disk.borrow())
                .map_err(|error| error.to_string())?;
        if changed {
            self.conflict.set(true);
            return Err("another program changed the file".to_string());
        }
        write_atomic(&self.path, bytes).map_err(|error| error.to_string())?;
        *self.disk.borrow_mut() = bytes.to_vec();
        self.set_saved(bytes.to_vec());
        (self.on_saved)(&self.path);
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        let bytes = rivet_files::fs::read(&self.path).ok()?;
        *self.loading.borrow_mut() = Some(bytes.clone());
        Some(bytes)
    }

    fn default_path(&self) -> Option<PathBuf> {
        Some(self.path.clone())
    }
}
