//! The files of a project folder and the changes the explorer makes to them.

use std::io;
use std::path::{Component, Path};

/// More entries than this are not listed.
pub const MOST: usize = 4000;

/// What a file is opened with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// The code editor.
    Text,
    /// The picture editor.
    Picture,
    /// The map editor.
    Map,
    /// The level editor.
    Level,
    /// The mesh editor.
    Mesh,
    /// The window that shows a figure while it moves.
    Figure,
    /// The previewer of recordings.
    Wave,
}

impl FileKind {
    /// Decided by the extension. Anything unknown is tried as text, which
    /// reports when it is not.
    pub fn of(name: &str) -> FileKind {
        let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        match extension.as_deref() {
            Some("png") => FileKind::Picture,
            Some("map") => FileKind::Map,
            Some("level") => FileKind::Level,
            Some("mesh") => FileKind::Mesh,
            Some("figure") => FileKind::Figure,
            Some("wav") => FileKind::Wave,
            _ => FileKind::Text,
        }
    }
}

/// A file or folder of the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// The path from the project's folder, with `/`.
    pub name: String,
    /// The last part of the path.
    pub label: String,
    /// How many folders it is in.
    pub depth: u16,
    /// Whether it is a folder.
    pub folder: bool,
}

/// Everything below `root` in the order it is shown: folders first, then
/// files, by name. The flag says that there was more than [`MOST`] to list.
/// `.git` is left out everywhere and `build` at the top.
///
/// # Errors
///
/// When `root` cannot be read. Unreadable folders below it show as empty.
pub fn scan(root: &Path) -> io::Result<(Vec<Node>, bool)> {
    listing(root, "")
}

/// Like [`scan`] for the folder `name` of the project at `root`.
///
/// # Errors
///
/// When the folder cannot be read.
pub fn scan_folder(root: &Path, name: &str) -> io::Result<(Vec<Node>, bool)> {
    listing(&root.join(name), &format!("{name}/"))
}

fn listing(folder: &Path, prefix: &str) -> io::Result<(Vec<Node>, bool)> {
    let mut found = Vec::new();
    walk(folder, prefix, 0, &mut found)?;
    let more = found.len() > MOST;
    found.truncate(MOST);
    Ok((found, more))
}

fn walk(folder: &Path, prefix: &str, depth: u16, found: &mut Vec<Node>) -> io::Result<()> {
    let mut entries = Vec::new();
    for entry in rivet_files::fs::read_dir(folder)? {
        let entry = entry?;
        let Ok(label) = entry.file_name().into_string() else {
            continue;
        };
        // `file_type` does not follow links, so a link cannot make a loop.
        let is_folder = entry.file_type()?.is_dir();
        let hidden = label == ".git" || (label == "build" && prefix.is_empty());
        if !(is_folder && hidden) {
            entries.push((!is_folder, label.to_lowercase(), label));
        }
    }
    entries.sort();
    for (file, _, label) in entries {
        if found.len() > MOST {
            break;
        }
        let name = format!("{prefix}{label}");
        found.push(Node {
            name: name.clone(),
            label: label.clone(),
            depth,
            folder: !file,
        });
        if !file {
            // An unreadable folder is listed without its contents.
            let _ = walk(&folder.join(&label), &format!("{name}/"), depth + 1, found);
        }
    }
    Ok(())
}

/// Checks a path typed by the user and writes it with `/`.
///
/// # Errors
///
/// When it is empty or leaves the project.
pub fn clean_name(typed: &str) -> Result<String, String> {
    let name = typed.trim().replace('\\', "/");
    let plain = |c: Component<'_>| matches!(c, Component::Normal(_));
    let parts_are_names = name
        .split('/')
        .all(|p| !p.is_empty() && p != "." && p != "..");
    if name.is_empty() {
        Err("type a file name".into())
    } else if !parts_are_names || name.contains(':') || !Path::new(&name).components().all(plain) {
        Err(format!("`{name}` is not a path inside the project"))
    } else {
        Ok(name)
    }
}

/// Creates a file with `contents`, and the folders it needs.
///
/// # Errors
///
/// When the name is taken or the file cannot be written.
pub fn create(root: &Path, name: &str, contents: &[u8]) -> Result<(), String> {
    let path = root.join(name);
    if rivet_files::exists(&path) {
        return Err(format!("{name} already exists"));
    }
    let failed = |e: io::Error| format!("cannot create {name}: {e}");
    if let Some(folder) = path.parent() {
        rivet_files::fs::create_dir_all(folder).map_err(failed)?;
    }
    rivet_files::fs::write(path, contents).map_err(failed)
}

/// Renames or moves a file or folder inside the project.
///
/// # Errors
///
/// When the new name is taken or the move fails.
pub fn rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    keep_manifest(from)?;
    let target = root.join(to);
    // A change of letter case only is not a clash.
    if rivet_files::exists(&target) && !from.eq_ignore_ascii_case(to) {
        return Err(format!("{to} already exists"));
    }
    let failed = |e: io::Error| format!("cannot rename {from}: {e}");
    if let Some(folder) = target.parent() {
        rivet_files::fs::create_dir_all(folder).map_err(failed)?;
    }
    rivet_files::fs::rename(root.join(from), target).map_err(failed)
}

/// Deletes a file, or a folder that is empty.
///
/// # Errors
///
/// When it cannot be deleted.
pub fn delete(root: &Path, name: &str) -> Result<(), String> {
    keep_manifest(name)?;
    let path = root.join(name);
    let outcome = if rivet_files::is_folder(&path) {
        rivet_files::fs::remove_dir(path)
    } else {
        rivet_files::fs::remove_file(path)
    };
    outcome.map_err(|e| format!("cannot delete {name}: {e}"))
}

/// Without its manifest the folder is not a project.
fn keep_manifest(name: &str) -> Result<(), String> {
    if name.eq_ignore_ascii_case(rivet_project::MANIFEST) {
        return Err(format!("{name} is the project itself and has to stay"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;

    #[test]
    fn folders_come_first_and_build_is_hidden() {
        let folder = TempFolder::new("files");
        let root = folder.path();
        for name in [
            "rivet.toml",
            "src/main.rv",
            "src/A.rv",
            "build/pc/x",
            ".git/y",
            "src/build/z",
            "gfx/a.png",
        ] {
            create(root, name, b"").unwrap();
        }
        let names: Vec<String> = scan(root).unwrap().0.into_iter().map(|n| n.name).collect();
        let expected = [
            "gfx",
            "gfx/a.png",
            "src",
            "src/build",
            "src/build/z",
            "src/A.rv",
            "src/main.rv",
            "rivet.toml",
        ];
        assert_eq!(names, expected);
    }

    #[test]
    fn a_folder_too_full_to_list_says_so() {
        let folder = TempFolder::new("full");
        for i in 0..MOST {
            std::fs::write(folder.path().join(i.to_string()), "").unwrap();
        }
        assert!(!scan(folder.path()).unwrap().1);
        std::fs::write(folder.path().join("one-more"), "").unwrap();
        let (listed, more) = scan(folder.path()).unwrap();
        assert!(more && listed.len() == MOST);
    }

    #[test]
    fn names_stay_inside_the_project() {
        assert_eq!(clean_name(" src\\a.rv "), Ok("src/a.rv".into()));
        for bad in ["", "..", "a/../b", "/a", "C:/a", "a//b", "a/"] {
            assert!(clean_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn files_are_renamed_and_deleted_but_not_overwritten() {
        let folder = TempFolder::new("rename");
        let root = folder.path();
        create(root, "a", b"1").unwrap();
        create(root, "b", b"2").unwrap();
        assert!(create(root, "a", b"").is_err());
        assert!(rename(root, "a", "b").is_err());
        rename(root, "a", "sub/c").unwrap();
        delete(root, "sub/c").unwrap();
        delete(root, "sub").unwrap();
        assert!(delete(root, "sub").is_err());
        assert!(delete(root, "rivet.toml").unwrap_err().contains("stay"));
    }

    #[test]
    fn kinds_follow_the_extension() {
        assert_eq!(FileKind::of("a.PNG"), FileKind::Picture);
        assert_eq!(FileKind::of("maps/a.map"), FileKind::Map);
        assert_eq!(FileKind::of("levels/a.level"), FileKind::Level);
        assert_eq!(FileKind::of("models/a.mesh"), FileKind::Mesh);
        assert_eq!(FileKind::of("models/a.obj"), FileKind::Text);
        assert_eq!(FileKind::of("models/a.figure"), FileKind::Figure);
        assert_eq!(FileKind::of("sounds/a.WAV"), FileKind::Wave);
        assert_eq!(FileKind::of("src/a.rv"), FileKind::Text);
        assert_eq!(FileKind::of("LICENSE"), FileKind::Text);
    }
}
