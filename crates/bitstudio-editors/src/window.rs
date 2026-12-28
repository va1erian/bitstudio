//! What the IDE keeps of an editor window it opened.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::app::{App, Ui};
use xui_core::backend::PlatformSpec;

use crate::EditorError;

/// An editor open in its own window.
///
/// Dropping it leaves the window open. Before the IDE quits, ask every window
/// with [`unsaved changes`](EditorWindow::has_unsaved_changes) to close: the
/// window then asks the user what to do with them. Quitting without that loses
/// them.
pub struct EditorWindow {
    path: PathBuf,
    dirty: Rc<Cell<bool>>,
    is_open: Rc<dyn Fn() -> bool>,
    request_close: Box<dyn Fn()>,
    reload_assets: Box<dyn Fn()>,
    show_line: Box<dyn Fn(usize)>,
}

impl EditorWindow {
    pub(crate) fn new(
        path: PathBuf,
        dirty: Rc<Cell<bool>>,
        is_open: impl Fn() -> bool + 'static,
        request_close: impl Fn() + 'static,
        reload_assets: impl Fn() + 'static,
        show_line: impl Fn(usize) + 'static,
    ) -> EditorWindow {
        let is_open: Rc<dyn Fn() -> bool> = Rc::new(is_open);
        #[cfg(target_arch = "wasm32")]
        {
            let (dirty, is_open) = (dirty.clone(), is_open.clone());
            bitstudio_page::guard(move || is_open().then(|| dirty.get()));
        }
        EditorWindow {
            path,
            dirty,
            is_open,
            request_close: Box::new(request_close),
            reload_assets: Box::new(reload_assets),
            show_line: Box::new(show_line),
        }
    }

    /// The file being edited, so the IDE does not open it twice.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the window is still open.
    pub fn is_open(&self) -> bool {
        (self.is_open)()
    }

    /// Whether the window is open with changes the file does not have.
    pub fn has_unsaved_changes(&self) -> bool {
        self.is_open() && self.dirty.get()
    }

    /// Tells a map window that pictures changed on disk, so that it reads its
    /// tile set again (call it from a picture window's `on_saved`). A picture
    /// window ignores it.
    pub fn reload_assets(&self) {
        if self.is_open() {
            (self.reload_assets)();
        }
    }

    /// Tells a map window to choose the thing on `line` of its file, counting
    /// from 1, and to scroll to it. A picture window ignores it.
    pub fn show_line(&self, line: usize) {
        if self.is_open() {
            (self.show_line)(line);
        }
    }

    /// Does what the window's close button does: it closes, first asking about
    /// unsaved changes.
    pub fn request_close(&self) {
        if self.is_open() {
            (self.request_close)();
        }
    }
}

/// An editor app that can run in a window of its own.
pub(crate) trait Editor: App + 'static {
    /// Set while there are changes the file does not have.
    fn dirty_flag(&self) -> Rc<Cell<bool>>;

    /// What the window's close button sends.
    fn close_message() -> Self::Msg;

    /// What makes the editor read the pictures it shows again, if it shows any
    /// other than the one it edits.
    fn reload_message() -> Option<Self::Msg> {
        None
    }

    /// What makes the editor show what is on a line of its file, if its file
    /// has lines.
    fn line_message(_line: usize) -> Option<Self::Msg> {
        None
    }
}

/// The app of a window whose editor may have failed to build.
pub(crate) struct Slot<A>(Option<A>);

impl<A> Slot<A> {
    /// Holds what was `built` and puts what `read` takes from it, or why there
    /// is none, in `outcome`.
    pub(crate) fn new<T>(
        built: Result<A, EditorError>,
        outcome: &mut Result<T, EditorError>,
        read: impl FnOnce(&A) -> T,
    ) -> Slot<A> {
        match built {
            Ok(app) => {
                *outcome = Ok(read(&app));
                Slot(Some(app))
            }
            Err(error) => {
                *outcome = Err(error);
                Slot(None)
            }
        }
    }
}

impl<A: Editor> App for Slot<A> {
    type Msg = A::Msg;

    fn update(&mut self, msg: A::Msg, ui: &mut Ui<A::Msg>) {
        if let Some(app) = self.0.as_mut() {
            app.update(msg, ui);
        }
    }
}

/// Opens a secondary window running the editor `build` makes. A window whose
/// editor fails to build is closed again and the error returned.
pub(crate) fn open_editor<M: 'static, A: Editor>(
    ui: &Ui<M>,
    spec: PlatformSpec,
    path: PathBuf,
    build: impl FnOnce(&mut Ui<A::Msg>) -> Result<A, EditorError>,
) -> Result<EditorWindow, EditorError>
where
    A::Msg: Clone,
{
    let mut outcome = Err(EditorError::other("the window was not built"));
    let handle = ui
        .open_window(spec, |child| {
            Slot::new(build(child), &mut outcome, A::dirty_flag)
        })
        .map_err(EditorError::other)?;
    match outcome {
        Ok(dirty) => {
            let (open, close, reload) = (handle.clone(), handle.clone(), handle.clone());
            Ok(EditorWindow::new(
                path,
                dirty,
                move || open.is_open(),
                move || close.send(A::close_message()),
                move || {
                    if let Some(message) = A::reload_message() {
                        reload.send(message);
                    }
                },
                move |line| {
                    if let Some(message) = A::line_message(line) {
                        handle.send(message);
                    }
                },
            ))
        }
        Err(error) => {
            handle.close();
            Err(error)
        }
    }
}
