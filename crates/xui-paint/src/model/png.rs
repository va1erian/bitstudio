//! Reading a PNG file into a [`Document`] and writing a document out.
//!
//! Everything here works on bytes and does no I/O itself. The file has no
//! layers: a document is written as the picture that its layers make.

use xui_core::image::Image;

use super::bitmap::Bitmap;
use super::history::DEFAULT_CAP;
use super::image::{Document, MEMORY_BUDGET};

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Reads a PNG file. The error is a short message for the status bar.
///
/// The size its header declares is checked first, since the decoder allocates
/// the whole picture from that header before reading a pixel.
pub(super) fn open(bytes: &[u8]) -> Result<Document, String> {
    if !bytes.starts_with(SIGNATURE) {
        return Err("this is not a PNG file".to_string());
    }
    let (width, height) = declared_size(bytes).ok_or("the picture is damaged")?;
    if !fits(width, height) {
        return Err(format!("the picture is too large ({width} x {height})"));
    }
    let image = Image::decode(bytes).map_err(|e| format!("the picture is damaged: {e}"))?;
    Document::from_bitmap(Bitmap::from_image(&image)).map_err(|e| e.to_string())
}

/// Encodes the visible layers of `doc`, composited, as a PNG file.
pub(super) fn save(doc: &Document) -> Result<Vec<u8>, String> {
    doc.flatten().encode_png().map_err(|e| e.to_string())
}

/// The size that the header after the signature declares.
fn declared_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    (bytes.get(12..16)? == b"IHDR").then_some((number(16)?, number(20)?))
}

/// Whether decoding a `width` x `height` picture stays inside the memory
/// budget next to the history's default cap. Decoding builds the picture and
/// then copies it into a bitmap, so it counts twice.
fn fits(width: u32, height: u32) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    let pixels = u64::from(width) * u64::from(height);
    pixels
        .saturating_mul(2 * 4)
        .saturating_add(DEFAULT_CAP as u64)
        <= MEMORY_BUDGET
}

#[cfg(test)]
mod tests;
