//! Opening and saving documents as the bytes of a PNG file. The caller moves
//! the bytes through a [`Storage`](crate::storage::Storage).

use super::Model;
use crate::model::{Document, png};

impl Model {
    /// Replaces the document with `doc` (a decoded file) and empties the
    /// history; refused, with the document untouched, over the memory budget.
    pub fn load_document(&mut self, doc: Document) -> Result<(), String> {
        self.check_fits(doc.width(), doc.height(), doc.layers().len())?;
        self.replace(doc);
        Ok(())
    }

    /// Opens a PNG file's bytes. On success the document is replaced and the
    /// history emptied; on failure nothing changes and the message is fit for
    /// the status bar.
    pub fn open_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.load_document(png::open(bytes)?)
    }

    /// The document as a PNG file, which has no layers: it gets the picture
    /// that they make, and the document keeps them.
    ///
    /// That picture is one more in memory, so it is checked against the budget
    /// first.
    pub fn save_bytes(&self) -> Result<Vec<u8>, String> {
        let (width, height) = self.doc.size();
        self.check_extra_fits(u64::from(width) * u64::from(height) * 4)?;
        png::save(&self.doc)
    }

    /// What a file cannot keep of the document, for a question to say; `None`
    /// when it keeps everything.
    pub fn layers_note(&self) -> Option<String> {
        let layers = self.doc.layers().len();
        (layers > 1).then(|| format!("The file is one picture, without the {layers} layers."))
    }
}
