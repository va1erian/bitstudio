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
}

/// Reads `root`/`name` as text.
///
/// # Errors
///
/// A message for people: the file is gone, too large or not text.
pub fn read_text(root: &Path, name: &str) -> Result<String, String> {
    let path = root.join(name);
    let failed = |e: io::Error| format!("cannot read {name}: {e}");
    let size = std::fs::metadata(&path).map_err(failed)?.len();
    if size > LARGEST {
        return Err(format!("{name} is too large to edit ({} MB)", size >> 20));
    }
    let bytes = std::fs::read(&path).map_err(failed)?;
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
        let raw = read_text(root, name)?;
        let bom = raw.starts_with(BOM);
        let raw = raw.strip_prefix(BOM).unwrap_or(&raw);
        let crlf = raw.contains("\r\n");
        let text = raw.replace("\r\n", "\n");
        Ok(Document {
            name: name.to_owned(),
            saved: text.clone(),
            text,
            crlf,
            bom,
        })
    }

    /// The text in the editor.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Takes the editor's text.
    pub fn set_text(&mut self, text: String) {
        self.text = text;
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
            std::fs::create_dir_all(folder).map_err(failed)?;
        }
        std::fs::write(&path, self.bytes()).map_err(failed)?;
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
        document.set_text("one\nthree\n".into());
        assert!(document.dirty());
        document.save(folder.path()).unwrap();
        assert!(!document.dirty());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            "\u{feff}one\r\nthree\r\n".as_bytes()
        );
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
}
