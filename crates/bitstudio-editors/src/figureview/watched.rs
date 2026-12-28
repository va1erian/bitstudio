//! The files that something was read from, to notice when another program writes one.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use crate::project::read_inside;

/// When a file was written and how long it is, or nothing where there is none.
type Stamp = Option<(SystemTime, u64)>;

/// The files of a project that were read, with what they were like.
#[derive(Default)]
pub(super) struct Watched(BTreeMap<String, Stamp>);

impl Watched {
    /// Reads the file at a path of the project at `root`. It counts too if it cannot be read,
    /// as it may be there later.
    pub(super) fn read(&mut self, root: &Path, path: &str) -> Result<Vec<u8>, String> {
        // Before the file is read, so that nothing written in between is missed.
        self.0.insert(path.to_owned(), stamp(&root.join(path)));
        read_inside(root, path)
    }

    /// Whether one of them is not as it was.
    pub(super) fn has_changed(&self, root: &Path) -> bool {
        let mut files = self.0.iter();
        files.any(|(path, known)| stamp(&root.join(path)) != *known)
    }
}

fn stamp(path: &Path) -> Stamp {
    let about = fs::metadata(path).ok()?;
    Some((about.modified().ok()?, about.len()))
}
