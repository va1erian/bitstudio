//! A text file open for editing.

use std::io;
use std::path::{Path, PathBuf};

/// Files larger than this are not opened in the editor.
const LARGEST: u64 = 2 << 20;

const BOM: &str = "\u{feff}";

/// A text file of the project and the text in its editor, which uses `\n`
/// line ends whatever the file uses.
#[derive(Clone, Debug)]
pub struct Document {
    /// The path from the project's folder, with `/`.
    pub name: String,
    saved: String,
    text: String,
    crlf: bool,
    bom: bool,
    /// The file's bytes as last read or written.
    disk: Vec<u8>,
}

/// `text` with every line end written `\n`.
fn unix_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Reads `root`/`name` as text.
///
/// # Errors
///
/// A message for people: the file is gone, too large or not text.
pub fn read_text(root: &Path, name: &str) -> Result<String, String> {
    let path = root.join(name);
    let failed = |e: io::Error| format!("cannot read {name}: {e}");
    let size = rivet_files::fs::metadata(&path).map_err(failed)?.len();
    if size > LARGEST {
        return Err(format!("{name} is too large to edit ({} MB)", size >> 20));
    }
    let bytes = rivet_files::fs::read(&path).map_err(failed)?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{name} is not UTF-8 text"))?;
    if text.contains('\0') {
        return Err(format!("{name} is not a text file"));
    }
    Ok(text)
}

impl Document {
    /// Opens `name` of the project at `root`.
    ///
    /// # Errors
    ///
    /// Like [`read_text`].
    pub fn open(root: &Path, name: &str) -> Result<Document, String> {
        let file = read_text(root, name)?;
        let bom = file.starts_with(BOM);
        let raw = file.strip_prefix(BOM).unwrap_or(&file);
        // A file with mixed line ends is saved with the ones most lines have.
        let crlf = raw.matches("\r\n").count() * 2 > raw.matches('\n').count();
        let text = unix_lines(raw);
        Ok(Document {
            name: name.to_owned(),
            saved: text.clone(),
            text,
            crlf,
            bom,
            disk: file.into_bytes(),
        })
    }

    /// The text in the editor.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text as the file has it.
    pub fn saved_text(&self) -> &str {
        &self.saved
    }

    /// Takes the editor's text, which may have pasted line ends in it.
    pub fn set_text(&mut self, text: &str) {
        self.text = unix_lines(text);
    }

    /// Whether the file is no longer what was last read or written.
    pub fn changed_on_disk(&self, root: &Path) -> bool {
        let path = root.join(&self.name);
        let same_size =
            rivet_files::fs::metadata(&path).is_ok_and(|m| m.len() == self.disk.len() as u64);
        !same_size || rivet_files::fs::read(path).map_or(true, |bytes| bytes != self.disk)
    }

    /// Reads the file again, dropping the changes made here.
    ///
    /// # Errors
    ///
    /// Like [`read_text`].
    pub fn reload(&mut self, root: &Path) -> Result<(), String> {
        *self = Document::open(root, &self.name)?;
        Ok(())
    }

    /// Whether there are changes to save.
    pub fn dirty(&self) -> bool {
        self.text != self.saved
    }

    /// The bytes [`Document::save`] would write.
    pub fn bytes(&self) -> Vec<u8> {
        let mut text = if self.crlf {
            self.text.replace('\n', "\r\n")
        } else {
            self.text.clone()
        };
        if self.bom {
            text.insert_str(0, BOM);
        }
        text.into_bytes()
    }

    /// Writes the file, creating its folder if it was deleted meanwhile.
    ///
    /// # Errors
    ///
    /// A message for people.
    pub fn save(&mut self, root: &Path) -> Result<(), String> {
        let path: PathBuf = root.join(&self.name);
        let failed = |e: io::Error| format!("cannot save {}: {e}", self.name);
        if let Some(folder) = path.parent() {
            rivet_files::fs::create_dir_all(folder).map_err(failed)?;
        }
        let bytes = self.bytes();
        rivet_files::replace(&path, &bytes).map_err(failed)?;
        self.disk = bytes;
        self.saved.clone_from(&self.text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;

    #[test]
    fn line_ends_and_the_bom_survive_saving() {
        let folder = TempFolder::new("document");
        let path = folder.path().join("a.rv");
        std::fs::write(&path, "\u{feff}one\r\ntwo\r\n").unwrap();
        let mut document = Document::open(folder.path(), "a.rv").unwrap();
        assert_eq!(document.text(), "one\ntwo\n");
        assert!(!document.dirty());
        document.set_text("one\nthree\n");
        assert!(document.dirty());
        document.save(folder.path()).unwrap();
        assert!(!document.dirty());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            "\u{feff}one\r\nthree\r\n".as_bytes()
        );
    }

    #[test]
    fn sources_and_sound_files_are_replaced_not_written_into() {
        let folder = TempFolder::new("replaced");
        for name in ["a.rv", "a.snd"] {
            let path = folder.path().join(name);
            std::fs::write(&path, "old").unwrap();
            // Another name for the same file shows what becomes of the old one.
            let kept = folder.path().join(format!("{name}.kept"));
            std::fs::hard_link(&path, &kept).unwrap();
            let mut document = Document::open(folder.path(), name).unwrap();
            document.set_text("new");
            document.save(folder.path()).unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), b"new");
            assert_eq!(std::fs::read(&kept).unwrap(), b"old");
        }
    }

    #[test]
    fn what_is_not_text_is_refused() {
        let folder = TempFolder::new("binary");
        std::fs::write(folder.path().join("a"), [0xff, 0xfe, 0]).unwrap();
        std::fs::write(folder.path().join("b"), [b'x', 0]).unwrap();
        for (name, part) in [("a", "UTF-8"), ("b", "not a text"), ("gone", "cannot read")] {
            let problem = Document::open(folder.path(), name).unwrap_err();
            assert!(problem.contains(part), "{problem}");
        }
    }

    #[test]
    fn mixed_and_pasted_line_ends_are_settled() {
        let folder = TempFolder::new("mixed");
        let path = folder.path().join("a");
        std::fs::write(&path, "a\nb\nc\r\nd\n").unwrap();
        let mut document = Document::open(folder.path(), "a").unwrap();
        assert!(!document.changed_on_disk(folder.path()));
        document.set_text("a\r\nb\rc\n");
        assert_eq!(document.text(), "a\nb\nc\n");
        document.save(folder.path()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nb\nc\n");
        std::fs::write(&path, "z\nz\nz\n").unwrap();
        assert!(
            document.changed_on_disk(folder.path()),
            "same size, new text"
        );
        document.reload(folder.path()).unwrap();
        assert_eq!(document.text(), "z\nz\nz\n");
        std::fs::remove_file(&path).unwrap();
        assert!(document.changed_on_disk(folder.path()));
    }
}
