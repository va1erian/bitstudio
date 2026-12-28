//! The picture editors' clipboard in a web page, which only holds what they copy: a page
//! is told of the pictures of other programs only while a key is pressed to paste.

use std::cell::RefCell;

use xui_paint::model::Bitmap;
use xui_paint::view::SystemClipboard;

thread_local! {
    static COPIED: RefCell<Option<Bitmap>> = const { RefCell::new(None) };
}

/// The clipboard that all picture editors share.
#[derive(Default)]
pub(super) struct DesktopClipboard {}

impl SystemClipboard for DesktopClipboard {
    fn offer(&self, picture: &Bitmap) -> Result<(), String> {
        COPIED.set(Some(picture.clone()));
        Ok(())
    }

    fn request(&self) -> Result<Option<Bitmap>, String> {
        Ok(COPIED.with_borrow(Clone::clone))
    }
}
