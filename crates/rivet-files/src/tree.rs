//! The files of a web page: `std::fs` over a tree in memory.
//!
//! Each thread has a tree of its own, so a page's workers have copies. They are kept
//! the same by handing on [`take_changes`], which lists what was done since the last
//! call, to [`apply`] of the others.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Something that happened to the tree. Paths have `/` between their parts and none
/// at the start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    /// The file has these contents now.
    File(String, Vec<u8>),
    /// The folder was made.
    Folder(String),
    /// The file, or the empty folder, is gone.
    Gone(String),
}

#[derive(Default)]
struct Tree {
    /// By path. Folders have no contents.
    entries: BTreeMap<String, Option<Vec<u8>>>,
    changes: Vec<Change>,
    /// Told of the first change after they were taken.
    told: Option<fn()>,
}

thread_local! {
    static TREE: RefCell<Tree> = RefCell::default();
}

impl Tree {
    fn note(&mut self, change: Change) {
        if let (true, Some(told)) = (self.changes.is_empty(), self.told) {
            told();
        }
        self.changes.push(change);
    }

    fn put(&mut self, path: String, contents: Option<Vec<u8>>) {
        self.note(match &contents {
            Some(bytes) => Change::File(path.clone(), bytes.clone()),
            None => Change::Folder(path.clone()),
        });
        self.entries.insert(path, contents);
    }

    fn take(&mut self, path: &str) -> Option<Option<Vec<u8>>> {
        let old = self.entries.remove(path)?;
        self.note(Change::Gone(path.to_owned()));
        Some(old)
    }

    fn is_folder(&self, path: &str) -> bool {
        path.is_empty() || matches!(self.entries.get(path), Some(None))
    }

    /// The names right inside the folder `path`, and whether they are folders.
    fn inside(&self, path: &str) -> Vec<(String, bool)> {
        let under = if path.is_empty() {
            String::new()
        } else {
            format!("{path}/")
        };
        let after = self.entries.range(under.clone()..);
        let below =
            after.map_while(|(name, contents)| Some((name.strip_prefix(&under)?, contents)));
        below
            .filter(|(name, _)| !name.contains('/'))
            .map(|(name, contents)| (name.to_owned(), contents.is_none()))
            .collect()
    }

    fn make_folders(&mut self, path: &str) -> Result<()> {
        let ends = path.match_indices('/').map(|(end, _)| end);
        for end in ends.chain([path.len()]) {
            let folder = &path[..end];
            match self.entries.get(folder) {
                Some(Some(_)) => return Err(ErrorKind::NotADirectory.into()),
                None if !folder.is_empty() => self.put(folder.to_owned(), None),
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether a file or a folder can be put at `path`.
    fn has_room(&self, path: &str) -> Result<()> {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        if path.is_empty() {
            return Err(ErrorKind::InvalidInput.into());
        }
        if !self.is_folder(folder) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(())
    }
}

/// The name of `path` in the tree.
fn key(path: &Path) -> Result<String> {
    let text = path.to_str().ok_or(ErrorKind::InvalidInput)?;
    let mut parts = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    Ok(parts.join("/"))
}

fn with<T>(path: impl AsRef<Path>, work: impl FnOnce(&mut Tree, String) -> Result<T>) -> Result<T> {
    let key = key(path.as_ref())?;
    TREE.with_borrow_mut(|tree| work(tree, key))
}

/// What was done to the tree since the last call.
pub fn take_changes() -> Vec<Change> {
    TREE.with_borrow_mut(|tree| std::mem::take(&mut tree.changes))
}

/// Has `told` called at the first change after each [`take_changes`]. It must not use
/// the files, which are being changed.
pub fn on_change(told: fn()) {
    TREE.with_borrow_mut(|tree| tree.told = Some(told));
}

/// Does what was done to another tree, without noting it as a change of this one.
/// The folder of a file is made if it is missing.
pub fn apply(change: Change) {
    TREE.with_borrow_mut(|tree| {
        let told = tree.told.take();
        let before = tree.changes.len();
        match change {
            Change::File(path, bytes) => {
                let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
                // A file where a folder should be makes way for nothing: the change
                // is of a tree in which it is not there.
                if tree.make_folders(folder).is_ok() {
                    tree.put(path, Some(bytes));
                }
            }
            Change::Folder(path) => {
                let _ = tree.make_folders(&path);
            }
            Change::Gone(path) => {
                tree.take(&path);
            }
        }
        tree.changes.truncate(before);
        tree.told = told;
    });
}

/// Everything in the tree, as the changes that make it from nothing.
pub fn everything() -> Vec<Change> {
    TREE.with_borrow(|tree| {
        let entries = tree.entries.iter();
        let change = |(path, contents): (&String, &Option<Vec<u8>>)| match contents {
            Some(bytes) => Change::File(path.clone(), bytes.clone()),
            None => Change::Folder(path.clone()),
        };
        entries.map(change).collect()
    })
}

/// `std::fs::read`.
///
/// # Errors
///
/// As there.
pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    with(path, |tree, key| match tree.entries.get(&key) {
        Some(Some(bytes)) => Ok(bytes.clone()),
        Some(None) => Err(ErrorKind::IsADirectory.into()),
        None => Err(ErrorKind::NotFound.into()),
    })
}

/// `std::fs::read_to_string`.
///
/// # Errors
///
/// As there.
pub fn read_to_string(path: impl AsRef<Path>) -> Result<String> {
    String::from_utf8(read(path)?).map_err(|error| Error::new(ErrorKind::InvalidData, error))
}

/// `std::fs::write`.
///
/// # Errors
///
/// As there.
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
    with(path, |tree, key| {
        tree.has_room(&key)?;
        if tree.is_folder(&key) {
            return Err(ErrorKind::IsADirectory.into());
        }
        tree.put(key, Some(bytes.as_ref().to_vec()));
        Ok(())
    })
}

/// [`write()`], which is never seen half done here.
///
/// # Errors
///
/// When the folder is missing.
pub fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    write(path, bytes)
}

/// Puts `bytes` into a new file at `path`.
///
/// # Errors
///
/// When there is something already, or the folder is missing.
pub fn create_new(path: &Path, bytes: &[u8]) -> Result<()> {
    if metadata(path).is_ok() {
        return Err(ErrorKind::AlreadyExists.into());
    }
    write(path, bytes)
}

/// `std::fs::copy`.
///
/// # Errors
///
/// As there.
pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<u64> {
    let bytes = read(from)?;
    write(to, &bytes)?;
    Ok(bytes.len() as u64)
}

/// `std::fs::create_dir_all`.
///
/// # Errors
///
/// As there.
pub fn create_dir_all(path: impl AsRef<Path>) -> Result<()> {
    with(path, |tree, key| tree.make_folders(&key))
}

/// `std::fs::remove_file`.
///
/// # Errors
///
/// As there.
pub fn remove_file(path: impl AsRef<Path>) -> Result<()> {
    with(path, |tree, key| match tree.entries.get(&key) {
        Some(Some(_)) => {
            tree.take(&key);
            Ok(())
        }
        Some(None) => Err(ErrorKind::IsADirectory.into()),
        None => Err(ErrorKind::NotFound.into()),
    })
}

/// `std::fs::remove_dir`.
///
/// # Errors
///
/// As there.
pub fn remove_dir(path: impl AsRef<Path>) -> Result<()> {
    with(path, |tree, key| {
        if !tree.is_folder(&key) {
            return Err(ErrorKind::NotFound.into());
        }
        if !tree.inside(&key).is_empty() {
            return Err(ErrorKind::DirectoryNotEmpty.into());
        }
        tree.take(&key);
        Ok(())
    })
}

/// `std::fs::remove_dir_all`.
///
/// # Errors
///
/// As there.
pub fn remove_dir_all(path: impl AsRef<Path>) -> Result<()> {
    with(path, |tree, key| {
        if !tree.is_folder(&key) {
            return Err(ErrorKind::NotFound.into());
        }
        for name in tree.whole(&key) {
            tree.take(&name);
        }
        Ok(())
    })
}

impl Tree {
    /// `path` and everything below it, what is deepest first.
    fn whole(&self, path: &str) -> Vec<String> {
        let under = format!("{path}/");
        let names = self.entries.keys().rev();
        let within = |name: &&String| *name == path || path.is_empty() || name.starts_with(&under);
        names.filter(within).cloned().collect()
    }
}

/// `std::fs::rename`, for a file or a folder with all it holds.
///
/// # Errors
///
/// As there.
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    let to = key(to.as_ref())?;
    with(from, |tree, from| {
        let Some(moved) = tree.entries.get(&from) else {
            return Err(ErrorKind::NotFound.into());
        };
        let folder = moved.is_none();
        tree.has_room(&to)?;
        if from == to {
            return Ok(());
        }
        if to.starts_with(&format!("{from}/")) {
            return Err(ErrorKind::InvalidInput.into());
        }
        // A file takes the place of a file, as on a disk.
        let taken = tree.entries.get(&to).map(Option::is_none);
        if taken.is_some_and(|there| there || folder) {
            return Err(ErrorKind::AlreadyExists.into());
        }
        let mut names = tree.whole(&from);
        names.reverse();
        for name in names {
            if let Some(contents) = tree.take(&name) {
                tree.put(format!("{to}{}", &name[from.len()..]), contents);
            }
        }
        Ok(())
    })
}

/// `std::fs::Metadata`, as far as there is any.
#[derive(Clone, Copy, Debug)]
pub struct Metadata {
    /// The length of a file.
    length: Option<u64>,
}

#[allow(clippy::len_without_is_empty)] // `std::fs::Metadata` has none either.
impl Metadata {
    /// The length of the file.
    pub fn len(&self) -> u64 {
        self.length.unwrap_or(0)
    }

    /// Whether it is a folder.
    pub fn is_dir(&self) -> bool {
        self.length.is_none()
    }

    /// Whether it is a file.
    pub fn is_file(&self) -> bool {
        self.length.is_some()
    }

    /// When it was changed, which nobody notes.
    ///
    /// # Errors
    ///
    /// Always.
    pub fn modified(&self) -> Result<SystemTime> {
        Err(ErrorKind::Unsupported.into())
    }
}

/// `std::fs::metadata`.
///
/// # Errors
///
/// As there.
pub fn metadata(path: impl AsRef<Path>) -> Result<Metadata> {
    with(path, |tree, key| {
        if key.is_empty() {
            return Ok(Metadata { length: None });
        }
        let contents = tree.entries.get(&key).ok_or(ErrorKind::NotFound)?;
        let length = contents.as_ref().map(|bytes| bytes.len() as u64);
        Ok(Metadata { length })
    })
}

/// `std::fs::DirEntry`.
#[derive(Clone, Debug)]
pub struct DirEntry {
    path: PathBuf,
    folder: bool,
}

/// `std::fs::FileType`.
#[derive(Clone, Copy, Debug)]
pub struct FileType {
    folder: bool,
}

impl FileType {
    /// Whether it is a folder.
    pub fn is_dir(&self) -> bool {
        self.folder
    }

    /// Whether it is a file.
    pub fn is_file(&self) -> bool {
        !self.folder
    }
}

impl DirEntry {
    /// The folder's path with the name.
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// The name.
    pub fn file_name(&self) -> OsString {
        self.path.file_name().unwrap_or_default().to_owned()
    }

    /// Whether it is a file or a folder.
    ///
    /// # Errors
    ///
    /// Never.
    pub fn file_type(&self) -> Result<FileType> {
        let folder = self.folder;
        Ok(FileType { folder })
    }
}

/// `std::fs::read_dir`, in the order of the names.
///
/// # Errors
///
/// As there.
pub fn read_dir(path: impl AsRef<Path>) -> Result<std::vec::IntoIter<Result<DirEntry>>> {
    let root = path.as_ref().to_owned();
    with(path, |tree, key| {
        if !tree.is_folder(&key) {
            return Err(ErrorKind::NotFound.into());
        }
        let entry = |(name, folder): (String, bool)| {
            let path = root.join(name);
            Ok(DirEntry { path, folder })
        };
        let found: Vec<_> = tree.inside(&key).into_iter().map(entry).collect();
        Ok(found.into_iter())
    })
}

#[cfg(test)]
mod tests;
