//! The picture editor: `xui-paint`'s `PaintApp` bound to one PNG file, in a
//! window of its own or in a widget of the host's.
//!
//! [`Picture`] is a file being edited, wherever that is. The user can move the
//! editor between the two places: it then closes and hands the host a
//! [`Picture`] that holds everything it had, to be shown in the other one.

#[cfg_attr(target_arch = "wasm32", path = "page_clipboard.rs")]
mod clipboard;
mod machines;
mod palettes;
mod storage;
mod tab;
mod window;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rivet_mir::Target;
use xui_core::Dip;
use xui_core::app::Ui;
use xui_core::backend::PlatformSpec;
use xui_paint::Msg;
use xui_paint::model::{Format, Model};
use xui_paint::view::Session;

use self::storage::FileStorage;
use crate::window::open_editor;
use crate::{EditorError, EditorWindow};

pub use self::tab::{PictureCommand, PictureTab, TabHooks};
pub use self::window::PictureWindow;

/// The window's size at 96 dpi.
const SIZE: (f32, f32) = (900.0, 640.0);

/// Told of a picture whose editor closed to be shown in the other place.
pub type OnMove = Rc<dyn Fn(Picture)>;

/// A PNG file to edit, or being edited with changes that are not saved yet.
#[derive(Clone)]
pub struct Picture {
    storage: Rc<FileStorage>,
    /// The machine whose colours are shown at first.
    target: Target,
    /// What the editor it was in last left, until another takes it up.
    session: Rc<RefCell<Option<Session>>>,
}

/// Where an editor is, and what its host wants to know.
struct Placement {
    /// What the View menu calls moving the editor to the other place.
    move_label: &'static str,
    /// Keys the host has a use for itself.
    withheld: &'static [Msg],
    on_move: OnMove,
    /// Told when the picture gets or loses unsaved changes.
    on_dirty: Box<dyn Fn()>,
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
    pub fn open(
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
    pub fn path(&self) -> &Path {
        self.storage.path()
    }

    /// The file's name without its folder.
    fn name(&self) -> String {
        let path = self.path();
        path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// Edits the picture in a window of its own. `on_move` is told when the
    /// user wants it in the host's window instead; the window is then closing.
    ///
    /// # Errors
    ///
    /// When the window cannot be made. The picture still has all it had.
    pub fn in_window<M: 'static>(
        &self,
        ui: &Ui<M>,
        on_move: OnMove,
    ) -> Result<EditorWindow, EditorError> {
        let spec =
            PlatformSpec::new(format!("{} - Paint", self.name())).size(Dip(SIZE.0), Dip(SIZE.1));
        let picture = self.clone();
        open_editor(ui, spec, self.path().to_owned(), move |child| {
            let placement = Placement {
                move_label: "Attac&h as a Tab",
                withheld: &[],
                on_move,
                on_dirty: Box::new(|| {}),
            };
            PictureWindow::create(child, &picture, Some(placement)).map_err(EditorError::other)
        })
    }
}
