//! The files of a project the editors read and write.

use std::fs;
use std::path::{Path, PathBuf};

use crate::EditorError;

/// The most pictures listed, so a huge folder cannot stall the editor.
const MAX_PICTURES: usize = 500;

/// The deepest folder searched for pictures.
const MAX_DEPTH: usize = 8;

/// Every PNG under `root`, relative to it with `/` separators, sorted.
/// Hidden folders and build output are skipped.
pub fn pictures(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    search(root, "", 0, &mut found);
    found.sort();
    found
}

fn search(folder: &Path, prefix: &str, depth: usize, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        if found.len() >= MAX_PICTURES {
            return;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        // `file_type` does not follow links, so a link cycle cannot recurse.
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            let skipped = name.starts_with('.') || name == "build" || name == "target";
            if !skipped && depth < MAX_DEPTH {
                let prefix = format!("{prefix}{name}/");
                search(&entry.path(), &prefix, depth + 1, found);
            }
        } else if name.to_ascii_lowercase().ends_with(".png") {
            found.push(format!("{prefix}{name}"));
        }
    }
}

/// Whether the file at `path` holds something other than `known`, the bytes
/// last read from or written to it. A file that is gone holds nothing that
/// writing could destroy.
pub(crate) fn changed_on_disk(path: &Path, known: &[u8]) -> Result<bool, EditorError> {
    match fs::read(path) {
        Ok(now) => Ok(now != known),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(EditorError::file(path, error)),
    }
}

/// Replaces the contents of `path`, so that a failed write leaves the old file.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EditorError> {
    let mut name = path
        .file_name()
        .ok_or_else(|| EditorError::file(path, "this is not a file name"))?
        .to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary: PathBuf = path.with_file_name(name);
    fs::write(&temporary, bytes)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|error| {
            // The temporary file is of no use once the save has failed.
            let _ = fs::remove_file(&temporary);
            EditorError::file(path, error)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_listed_and_writes_replace_whole_files() {
        let root = std::env::temp_dir().join(format!("bitstudio-project-{}", std::process::id()));
        for folder in ["gfx/more", "build", ".git"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        for file in ["z.PNG", "gfx/a.png", "gfx/more/b.png", "build/c.png"] {
            write_atomic(&root.join(file), b"old").unwrap();
        }
        write_atomic(&root.join(".git/d.png"), b"old").unwrap();
        assert_eq!(pictures(&root), ["gfx/a.png", "gfx/more/b.png", "z.PNG"]);
        write_atomic(&root.join("z.PNG"), b"new").unwrap();
        assert_eq!(fs::read(root.join("z.PNG")).unwrap(), b"new");
        assert!(write_atomic(&root.join("none/a.png"), b"x").is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 4, "no temporary file");
        fs::remove_dir_all(&root).unwrap();
    }
}
