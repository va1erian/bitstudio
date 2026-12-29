//! The picture editor: `xui-paint`'s `PaintApp` bound to one PNG file.

#[cfg_attr(target_arch = "wasm32", path = "page_clipboard.rs")]
mod clipboard;
mod machines;
mod palettes;
mod storage;
mod window;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rivet_mir::Target;
use xui_paint::model::{Format, Model};
use xui_paint::view::Session;

use self::storage::FileStorage;
use crate::EditorError;
use crate::project::file_name;

pub use self::window::PictureWindow;

/// A PNG file to edit, or being edited with changes that are not saved yet.
#[derive(Clone)]
pub(crate) struct Picture {
    storage: Rc<FileStorage>,
    /// The machine whose colours are shown at first.
    target: Target,
    /// What the editor it was in last left, until another takes it up.
    session: Rc<RefCell<Option<Session>>>,
}

impl Picture {
    /// The PNG at `path`. Save writes it back, alpha kept, and then tells
    /// `on_saved`, as it does of each palette saved. The colours are shown as
    /// `target` has them at first.
    ///
    /// # Errors
    ///
    /// When the file is not a picture the editor can read, so that it never
    /// opens a blank picture that Save would write over it.
    pub(crate) fn open(
        path: impl Into<PathBuf>,
        target: Target,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<Picture, EditorError> {
        let path = path.into();
        let bytes =
            rivet_files::fs::read(&path).map_err(|error| EditorError::file(&path, error))?;
        match Model::new(1, 1).open_bytes(&bytes) {
            Ok(Format::Png) => {}
            // Save writes PNG, which must not replace a file of another kind.
            Ok(_) => return Err(EditorError::file(&path, "this is not a PNG file")),
            Err(error) => return Err(EditorError::file(&path, error)),
        }
        Ok(Picture {
            storage: Rc::new(FileStorage::new(path, Rc::new(on_saved))),
            target,
            session: Rc::default(),
        })
    }

    /// The file.
    fn path(&self) -> &Path {
        self.storage.path()
    }

    /// The file's name without its folder.
    fn name(&self) -> String {
        file_name(self.path())
    }
}
