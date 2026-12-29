//! The files of a project the editors read and write.

use rivet_files::{fs, versions};
use rivet_mir::Kind;
use std::cell::{Cell, RefCell};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use crate::EditorError;

/// The most files listed, so a huge folder cannot stall the editor.
const MAX_FILES: usize = 500;

/// The deepest folder searched.
const MAX_DEPTH: usize = 8;

/// Every PNG under `root` as programs call it, relative to it with `/` separators, sorted:
/// `a.png` for `a.md.png`, too. Hidden folders and build output are skipped.
pub fn pictures(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    search(root, "", 0, ".png", &mut found);
    for name in &mut found {
        let (common, words) = versions::parts(name);
        // Dots may also be in the name of a picture for all machines, such as `a.v2.png`.
        if words.iter().all(|word| is_machine(word)) {
            *name = common;
        }
    }
    found.sort();
    found.dedup();
    found
}

/// Whether files can be for a machine with this name, of any kind of project.
fn is_machine(word: &str) -> bool {
    Kind::ALL.iter().any(|kind| kind.target(word).is_some())
}

/// Every mesh under `root`, in the same way: `.mesh` files and those of other programs.
pub(crate) fn meshes(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    search(root, "", 0, ".mesh", &mut found);
    search(root, "", 0, ".obj", &mut found);
    found.sort();
    found
}

/// Where the file at a path of the project at `root` is. A path that leads out of it is
/// refused, as the compiler refuses it.
pub(crate) fn inside(root: &Path, path: &str) -> Result<PathBuf, String> {
    let plain = |part: Component<'_>| matches!(part, Component::Normal(_));
    if path.contains(['\\', ':']) || !Path::new(path).components().all(plain) {
        return Err("write the path from the project's folder, with `/`".into());
    }
    Ok(root.join(path))
}

/// Reads the file at a path of the project at `root`, or says why not. If there are only
/// versions of it for certain machines, it is the first of these.
pub(crate) fn read_inside(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    let mut file = inside(root, path)?;
    if !rivet_files::exists(&file)
        && let Some(version) = versions::of(root, path).unwrap_or_default().first()
    {
        file = root.join(version);
    }
    fs::read(file).map_err(|error| error.to_string())
}

/// The texts of the code files in `src` under `root`, by name. Files that
/// cannot be read are left out: the compiler reports them.
pub(crate) fn sources(root: &Path) -> Vec<String> {
    let (root, mut found) = (root.join("src"), Vec::new());
    search(&root, "", 0, ".rv", &mut found);
    found.sort();
    let texts = found.iter().map(|name| fs::read_to_string(root.join(name)));
    texts.filter_map(Result::ok).collect()
}

fn search(folder: &Path, prefix: &str, depth: usize, ending: &str, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        if found.len() >= MAX_FILES {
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
                search(&entry.path(), &prefix, depth + 1, ending, found);
            }
        } else if name.to_ascii_lowercase().ends_with(ending) {
            found.push(format!("{prefix}{name}"));
        }
    }
}

/// A text file that is edited, and what is known of it on the disk, so that nothing is
/// destroyed that another program wrote in the meantime. Its clones are the same file, for
/// the editors that show it one after the other.
#[derive(Clone)]
pub(crate) struct OpenFile(Rc<Known>);

struct Known {
    path: PathBuf,
    /// The file as last read or written here.
    disk: RefCell<Vec<u8>>,
    /// Set when a save was refused because the file had changed.
    conflict: Cell<bool>,
    /// The hook told about each save.
    on_saved: Box<dyn Fn(&Path)>,
}

impl OpenFile {
    /// The file at `path`, which was read as `disk`.
    pub(crate) fn new(
        path: PathBuf,
        disk: Vec<u8>,
        on_saved: impl Fn(&Path) + 'static,
    ) -> OpenFile {
        OpenFile(Rc::new(Known {
            path,
            disk: RefCell::new(disk),
            conflict: Cell::new(false),
            on_saved: Box::new(on_saved),
        }))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0.path
    }

    /// Whether the file was last read or written here as `disk`.
    pub(crate) fn is(&self, disk: &[u8]) -> bool {
        *self.0.disk.borrow() == disk
    }

    /// Records what the file was read as.
    pub(crate) fn read_as(&self, disk: Vec<u8>) {
        *self.0.disk.borrow_mut() = disk;
    }

    /// Refuses a save over a file that changed, and remembers that for
    /// [`take_conflict`](OpenFile::take_conflict).
    pub(crate) fn check(&self) -> Result<(), EditorError> {
        if changed_on_disk(self.path(), &self.0.disk.borrow())? {
            self.0.conflict.set(true);
            let what = "another program changed the file; it was not overwritten";
            return Err(EditorError::file(self.path(), what));
        }
        Ok(())
    }

    /// Writes the file whatever it holds now.
    pub(crate) fn write(&self, text: String) -> Result<(), EditorError> {
        let text = text.into_bytes();
        write_atomic(self.path(), &text)?;
        self.read_as(text);
        Ok(())
    }

    /// Tells the hook that the file was written.
    pub(crate) fn tell_saved(&self) {
        (self.0.on_saved)(self.path());
    }

    /// Whether a save was refused since the last call because the file had changed.
    pub(crate) fn take_conflict(&self) -> bool {
        self.0.conflict.take()
    }
}

/// The name of a file, for titles.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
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
    rivet_files::replace(path, bytes).map_err(|error| EditorError::file(path, error))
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
        for file in [
            "z.PNG",
            "gfx/a.png",
            "gfx/a.md.png",
            "gfx/more/b.snes.png",
            "gfx/a.v2.png",
            "gfx/c.v2.snes.png",
            "build/c.png",
        ] {
            write_atomic(&root.join(file), b"old").unwrap();
        }
        write_atomic(&root.join(".git/d.png"), b"old").unwrap();
        let listed = [
            "gfx/a.png",
            "gfx/a.v2.png",
            "gfx/c.v2.snes.png",
            "gfx/more/b.png",
            "z.PNG",
        ];
        assert_eq!(pictures(&root), listed);
        write_atomic(&root.join("z.PNG"), b"new").unwrap();
        assert_eq!(fs::read(root.join("z.PNG")).unwrap(), b"new");
        assert!(
            read_inside(&root, "gfx/more/b.png").is_ok(),
            "a version of it"
        );
        assert!(read_inside(&root, "gfx/more/c.png").is_err());
        assert!(write_atomic(&root.join("none/a.png"), b"x").is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 4, "no temporary file");
        fs::remove_dir_all(&root).unwrap();
    }
}
