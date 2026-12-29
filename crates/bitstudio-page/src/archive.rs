//! Projects as ZIP archives, the one form in which a page can take and give a folder.

use rivet_files::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// The most bytes that an archive may unpack to: it all stays in memory.
const LARGEST: u64 = 256 << 20;
/// The most files and folders in an archive.
const MOST: usize = 20_000;

/// Packs the files in `folder` for which `wanted` says so. It is given each path in the
/// folder, of folders too; what is in a folder that is not wanted is not asked for.
///
/// # Errors
///
/// When a file cannot be read.
pub fn pack(folder: &Path, wanted: &dyn Fn(&Path) -> bool) -> Result<Vec<u8>, String> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    add(&mut archive, folder, Path::new(""), wanted)?;
    let packed = archive.finish().map_err(|error| error.to_string())?;
    Ok(packed.into_inner())
}

fn add(
    archive: &mut ZipWriter<Cursor<Vec<u8>>>,
    root: &Path,
    folder: &Path,
    wanted: &dyn Fn(&Path) -> bool,
) -> Result<(), String> {
    // Without a date: there may be no clock, and the same project gives the same file.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    let failed = |path: &Path, why: String| format!("cannot pack {}: {why}", path.display());
    let entries = fs::read_dir(root.join(folder)).map_err(|e| failed(folder, e.to_string()))?;
    let mut names = Vec::new();
    for entry in entries {
        names.push(
            entry
                .map_err(|e| failed(folder, e.to_string()))?
                .file_name(),
        );
    }
    names.sort();
    for name in names {
        let path = folder.join(name);
        if !wanted(&path) {
            continue;
        }
        if rivet_files::is_folder(&root.join(&path)) {
            add(archive, root, &path, wanted)?;
            continue;
        }
        let bytes = fs::read(root.join(&path)).map_err(|e| failed(&path, e.to_string()))?;
        let name = path.to_string_lossy().replace('\\', "/");
        let begun = archive.start_file(name, options);
        begun.map_err(|e| failed(&path, e.to_string()))?;
        let written = archive.write_all(&bytes);
        written.map_err(|e| failed(&path, e.to_string()))?;
    }
    Ok(())
}

/// Unpacks the archive `bytes` into the folder `into`, which is made.
///
/// # Errors
///
/// When it is damaged, too large, or has a path that leads out of the folder. Nothing
/// is written then, unless writing itself fails.
pub fn unpack(bytes: &[u8], into: &Path) -> Result<(), String> {
    let files = read(bytes)?;
    fs::create_dir_all(into).map_err(|error| error.to_string())?;
    for (path, bytes) in files {
        let path = into.join(path);
        let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
        let written = folder.and_then(|()| fs::write(&path, bytes));
        written.map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    Ok(())
}

/// The files in an archive.
fn read(bytes: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let bad = |error: zip::result::ZipError| format!("this is no ZIP archive: {error}");
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    if archive.len() > MOST {
        return Err("the archive has too many files".into());
    }
    let mut files = Vec::new();
    let mut left = LARGEST;
    for index in 0..archive.len() {
        let file = archive.by_index(index).map_err(bad)?;
        let name = file.name().map_err(bad)?.into_owned();
        let path = file.enclosed_name();
        let path = path.ok_or_else(|| format!("the archive has a bad path: {name}"))?;
        if file.is_dir() {
            continue;
        }
        let mut contents = Vec::new();
        // What an archive says of its sizes may be wrong.
        let read = file.take(left + 1).read_to_end(&mut contents);
        read.map_err(|error| format!("{name} is damaged: {error}"))?;
        left = (left.checked_sub(contents.len() as u64)).ok_or("the archive is too large")?;
        files.push((path, contents));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let name = format!("bitstudio-{name}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&path);
            Folder(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_comes_back_out_without_what_is_not_wanted() {
        let (from, to) = (Folder::new("pack"), Folder::new("unpack"));
        for (name, text) in [
            ("a.txt", "one"),
            ("src/main.rv", "two"),
            ("build/x", "three"),
        ] {
            let path = from.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let packed = pack(&from.0, &|path| path != Path::new("build")).unwrap();
        unpack(&packed, &to.0).unwrap();
        let read = |name: &str| std::fs::read_to_string(to.0.join(name)).ok();
        assert_eq!(read("a.txt").as_deref(), Some("one"));
        assert_eq!(read("src/main.rv").as_deref(), Some("two"));
        assert_eq!(read("build/x"), None);
    }

    #[test]
    fn a_path_out_of_the_folder_is_refused_and_writes_nothing() {
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        for name in ["good.txt", "../bad.txt"] {
            archive
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
        }
        let bytes = archive.finish().unwrap().into_inner();
        let to = Folder::new("escape");
        let problem = unpack(&bytes, &to.0).unwrap_err();
        assert!(problem.contains("bad path"), "{problem}");
        assert!(!to.0.exists());
    }

    #[test]
    fn damaged_archives_are_errors() {
        let from = Folder::new("damage");
        std::fs::create_dir_all(&from.0).unwrap();
        std::fs::write(from.0.join("a.txt"), "some text, some text").unwrap();
        let packed = pack(&from.0, &|_| true).unwrap();
        let to = Folder::new("damaged");
        assert!(unpack(b"not a zip", &to.0).is_err());
        for length in 0..packed.len() {
            assert!(unpack(&packed[..length], &to.0).is_err(), "{length}");
        }
        for at in 0..packed.len() {
            let mut bytes = packed.clone();
            bytes[at] ^= 0x55;
            // Some bytes do not matter; none may panic.
            let _ = read(&bytes);
        }
    }
}
