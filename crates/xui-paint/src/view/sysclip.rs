//! The seam to the clipboard shared with other programs.
//!
//! The crate names no backend, so a host that has a clipboard implements
//! [`SystemClipboard`] and hands it to
//! [`PaintApp::set_system_clipboard`](super::PaintApp::set_system_clipboard).
//! The editor also keeps every copy itself, so copy and paste inside it work
//! without one.

use crate::model::Bitmap;

/// A clipboard of pictures shared with other programs. An error is a short,
/// human-readable message.
pub trait SystemClipboard {
    /// Replaces what the clipboard holds with `picture`.
    fn offer(&self, picture: &Bitmap) -> Result<(), String>;

    /// The picture it holds, or `None` when it holds none (nothing, or text).
    fn request(&self) -> Result<Option<Bitmap>, String>;
}
