//! The desktop's clipboard, for the picture editor.

use std::borrow::Cow;
use std::cell::RefCell;

use arboard::{Clipboard, Error, ImageData};
use xui_core::image::Image;
use xui_paint::model::Bitmap;
use xui_paint::view::SystemClipboard;

/// The clipboard every program on the desktop shares.
#[derive(Default)]
pub(super) struct DesktopClipboard {
    /// Connected at the first copy or paste, then kept: on X11 and Wayland a
    /// copied picture is served by the program that copied it.
    connection: RefCell<Option<Clipboard>>,
}

impl DesktopClipboard {
    fn with<T>(&self, use_it: impl FnOnce(&mut Clipboard) -> Result<T, Error>) -> Result<T, Error> {
        let mut connection = self.connection.borrow_mut();
        let clipboard = match &mut *connection {
            Some(clipboard) => clipboard,
            empty => empty.insert(Clipboard::new()?),
        };
        use_it(clipboard)
    }
}

impl SystemClipboard for DesktopClipboard {
    fn offer(&self, picture: &Bitmap) -> Result<(), String> {
        let image = ImageData {
            width: picture.width() as usize,
            height: picture.height() as usize,
            bytes: Cow::Borrowed(picture.pixels()),
        };
        self.with(|clipboard| clipboard.set_image(image))
            .map_err(|error| error.to_string())
    }

    fn request(&self) -> Result<Option<Bitmap>, String> {
        let image = match self.with(Clipboard::get_image) {
            Ok(image) => image,
            Err(Error::ContentNotAvailable) => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let side = |length: usize| u32::try_from(length).map_err(|_| "the picture is too large");
        let (width, height) = (side(image.width)?, side(image.height)?);
        Image::from_rgba(width, height, image.bytes.into_owned())
            .map(|image| Some(Bitmap::from_image(&image)))
            .map_err(|_| "the picture is damaged".to_string())
    }
}
