//! The files that something was read from, to notice when another program writes one.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::project::inside;

/// When a file was written and how long it is, or nothing where there is none.
type Stamp = Option<(SystemTime, u64)>;

/// What a file was like when it was read.
#[derive(Clone, Copy)]
struct Known {
    stamp: Stamp,
    was_read: bool,
}

/// The files of a project that were read, with what they were like.
#[derive(Default)]
pub(super) struct Watched(BTreeMap<PathBuf, Known>);

impl Watched {
    /// Reads the file at a path of the project at `root`. It counts too if it cannot be read,
    /// as it may be there later. What is not in the project is not even looked for: it could
    /// be on another computer.
    pub(super) fn read(&mut self, root: &Path, path: &str) -> Result<Vec<u8>, String> {
        let file = inside(root, path)?;
        // Before the file is read, so that nothing written in between is missed.
        let stamp = stamp(&file);
        let bytes = fs::read(&file).map_err(|error| error.to_string());
        let was_read = bytes.is_ok();
        self.0.insert(file, Known { stamp, was_read });
        bytes
    }

    /// Whether one of them is not as it was.
    pub(super) fn has_changed(&self) -> bool {
        self.0.iter().any(|(file, known)| {
            stamp(file) != known.stamp || !known.was_read && is_free_now(file, known.stamp)
        })
    }
}

/// Whether a file that is there can be read, though it could not before. Another program may
/// have held it, which leaves no mark on it.
fn is_free_now(file: &Path, stamp: Stamp) -> bool {
    stamp.is_some() && fs::read(file).is_ok()
}

fn stamp(path: &Path) -> Stamp {
    let about = fs::metadata(path).ok()?;
    Some((about.modified().ok()?, about.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_outside_the_project_is_not_looked_for() {
        let mut watched = Watched::default();
        for path in ["/etc/hosts", "//elsewhere/share/a.mesh", "../a.mesh"] {
            assert!(watched.read(Path::new("."), path).is_err());
        }
        assert!(watched.0.is_empty());
    }

    #[test]
    fn a_file_that_was_held_is_read_when_it_is_free() {
        let mut watched = Watched::default();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        watched.read(root, "Cargo.toml").unwrap();
        assert!(watched.read(root, "none.mesh").is_err());
        assert!(!watched.has_changed());
        for known in watched.0.values_mut() {
            known.was_read = false;
        }
        assert!(watched.has_changed());
    }
}
