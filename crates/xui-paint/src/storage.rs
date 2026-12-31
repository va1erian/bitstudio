//! The persistence seam.
//!
//! The editor never calls a filesystem itself: it hands bytes to its
//! [`Storage`] and asks for them back. A failing save or load is reported in the
//! status bar and never panics.

use std::path::PathBuf;

use crate::model::Swatches;

/// The one place a picture is loaded from and saved to, as a PNG file.
pub trait Storage {
    /// Writes `bytes`. An error is a short, human-readable message.
    fn save(&self, bytes: &[u8]) -> Result<(), String>;

    /// Reads the last saved bytes, or `None` when nothing is stored or the
    /// read failed.
    fn load(&self) -> Option<Vec<u8>>;

    /// The file, if the store is one: the window title names it.
    fn path(&self) -> Option<PathBuf> {
        None
    }
}

/// Where palettes are kept, to use one again for another picture.
pub trait PaletteStore {
    /// The names of what [`load`](PaletteStore::load) can read, in the order to
    /// list them.
    fn list(&self) -> Vec<String>;

    /// Reads the colours of `name`, one of the listed ones.
    fn load(&self, name: &str) -> Result<Swatches, String>;

    /// How a palette saved as `name`, which the user typed, will be listed.
    fn saved_name(&self, name: &str) -> String;

    /// Keeps `swatches` under a name the user typed, replacing a palette that
    /// has it.
    fn save(&self, name: &str, swatches: &Swatches) -> Result<(), String>;
}
