//! Saving a file whole or not at all: the one way the tools write what a person
//! would miss, such as sources, maps, pictures, saved games and settings.

use std::fs::{self, File, Permissions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// Puts `bytes` into a new file at `path`.
///
/// # Errors
///
/// When there is something already, or it cannot be written; then nothing is left
/// of it.
pub fn create_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let file = File::create_new(path)?;
    let written = fill(file, bytes, None);
    if written.is_err() {
        // Half a file would pass for a whole one.
        let _ = fs::remove_file(path);
    }
    written
}

/// Replaces what `path` holds with `bytes`, or makes the file. A crash or a
/// failure leaves the old contents, never a part of the new ones: they are
/// written to a file beside it, which takes its name once they are on the disk.
///
/// A link is followed, and the permissions of the file stay.
///
/// # Errors
///
/// When the file is read-only, or cannot be written or renamed. Its folder has
/// to exist.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Renaming over a link would put a file in its place.
    let path = followed(path)?;
    let permissions = match fs::metadata(&path) {
        Ok(data) => Some(data.permissions()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    // Renaming would get past the protection, which writing in place did not.
    if permissions.as_ref().is_some_and(Permissions::readonly) {
        let message = "the file is read-only";
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
    }
    let (temporary, file) = beside(&path)?;
    let written = fill(file, bytes, permissions).and_then(|()| fs::rename(&temporary, &path));
    if written.is_err() {
        // It is of no use once the save has failed.
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Where `path` leads through links, whether or not there is a file at the end.
fn followed(path: &Path) -> io::Result<PathBuf> {
    let mut path = path.to_owned();
    // As many as Linux follows; more is taken for a circle.
    for _ in 0..40 {
        if !path.is_symlink() {
            return Ok(path);
        }
        let to = fs::read_link(&path)?;
        path = path
            .parent()
            .map_or_else(|| to.clone(), |from| from.join(&to));
    }
    Err(io::Error::other("too many links"))
}

/// A new, empty file in the folder of `path`, under a name of its own.
fn beside(path: &Path) -> io::Result<(PathBuf, File)> {
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "this is not a file name"))?;
    loop {
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let mut name = name.to_owned();
        name.push(format!(".{}.{number}.tmp", std::process::id()));
        let temporary = path.with_file_name(name);
        match File::create_new(&temporary) {
            Ok(file) => return Ok((temporary, file)),
            // Left over from a crash.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

fn fill(mut file: File, bytes: &[u8], permissions: Option<Permissions>) -> io::Result<()> {
    file.write_all(bytes)?;
    if let Some(permissions) = permissions {
        // Some file systems have none to set, and the contents matter more.
        let _ = file.set_permissions(permissions);
    }
    // Else a power cut can leave the new name with nothing in it.
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder of this test's own.
    fn folder(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("rivet-files-{name}-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn count(root: &Path) -> usize {
        fs::read_dir(root).unwrap().count()
    }

    #[test]
    fn the_old_file_is_never_written_into() {
        let root = folder("whole");
        let path = root.join("a.txt");
        replace(&path, b"old").unwrap();
        // Another name for the same file shows what becomes of the old one.
        fs::hard_link(&path, root.join("kept")).unwrap();
        replace(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read(root.join("kept")).unwrap(), b"old");
        assert_eq!(count(&root), 2, "no temporary file");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failed_save_leaves_things_as_they_were() {
        let root = folder("failed");
        assert!(replace(&root.join("none/a.txt"), b"x").is_err());
        // A folder cannot be renamed over.
        fs::create_dir(root.join("taken")).unwrap();
        assert!(replace(&root.join("taken"), b"x").is_err());
        assert!(root.join("taken").is_dir());
        assert_eq!(count(&root), 1, "no temporary file");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_new_file_takes_nothing_over() {
        let root = folder("new");
        let path = root.join("a.txt");
        create_new(&path, b"old").unwrap();
        let error = create_new(&path, b"new").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_read_only_file_is_left_alone() {
        let root = folder("read-only");
        let path = root.join("a.txt");
        replace(&path, b"old").unwrap();
        let writable = fs::metadata(&path).unwrap().permissions();
        let mut protected = writable.clone();
        protected.set_readonly(true);
        fs::set_permissions(&path, protected).unwrap();
        let error = replace(&path, b"new").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        fs::set_permissions(&path, writable).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_and_the_permissions_stay() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = folder("link");
        let (file, link) = (root.join("run.sh"), root.join("link"));
        replace(&file, b"old").unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o751)).unwrap();
        symlink(&file, &link).unwrap();
        replace(&link, b"new").unwrap();
        assert!(link.is_symlink());
        assert_eq!(fs::read(&file).unwrap(), b"new");
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o751
        );
        // A link to a file that is not there yet makes it, as writing to it would.
        let (ahead, later) = (root.join("ahead"), root.join("later"));
        symlink("later", &ahead).unwrap();
        replace(&ahead, b"made").unwrap();
        assert!(ahead.is_symlink());
        assert_eq!(fs::read(&later).unwrap(), b"made");
        let circle = root.join("circle");
        symlink("circle", &circle).unwrap();
        assert!(replace(&circle, b"x").is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
