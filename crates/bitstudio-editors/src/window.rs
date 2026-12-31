//! What the IDE keeps of an editor window it opened.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::app::{App, Ui};
use xui_core::backend::{PlatformSpec, WidgetId};

use crate::EditorError;

/// An editor open in its own window.
///
/// Dropping it leaves the window open. Before the IDE quits, ask every window
/// with [`unsaved changes`](EditorWindow::has_unsaved_changes) to close: the
/// window then asks the user what to do with them. Quitting without that loses
/// them.
pub struct EditorWindow {
    path: PathBuf,
    flags: Flags,
    is_open: Rc<dyn Fn() -> bool>,
    ask: Box<dyn Fn(Ask)>,
}

impl EditorWindow {
    fn new(
        path: PathBuf,
        flags: Flags,
        is_open: impl Fn() -> bool + 'static,
        ask: impl Fn(Ask) + 'static,
    ) -> EditorWindow {
        let is_open: Rc<dyn Fn() -> bool> = Rc::new(is_open);
        #[cfg(target_arch = "wasm32")]
        {
            let (flags, is_open) = (flags.clone(), is_open.clone());
            bitstudio_page::guard(move || {
                is_open().then(|| flags.dirty.get() || flags.layered.get())
            });
        }
        EditorWindow {
            path,
            flags,
            is_open,
            ask: Box::new(ask),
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
        self.is_open() && self.flags.dirty.get()
    }

    /// Whether the window is open with a picture that has layers, which its
    /// file cannot keep.
    pub fn has_layers(&self) -> bool {
        self.is_open() && self.flags.layered.get()
    }

    /// Tells the editor that other files of the project were written, so that it reads the
    /// pictures, the meshes and the code again that it shows. That of a picture ignores it.
    pub fn reload_assets(&self) {
        self.ask(Ask::Reload);
    }

    /// Shows what is on `line` of the file, counting from 1. The editor of a picture and what
    /// shows a figure ignore it.
    pub fn show_line(&self, line: usize) {
        self.ask(Ask::ShowLine(line));
    }

    /// Does what the window's close button does: it closes, first asking about
    /// unsaved changes and about layers.
    pub fn request_close(&self) {
        self.ask(Ask::Close);
    }

    fn ask(&self, ask: Ask) {
        if self.is_open() {
            (self.ask)(ask);
        }
    }
}

/// What the host's menu can ask of an editor. An editor ignores what it does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorCommand {
    /// Undo the last change.
    Undo,
    /// Make the change undone last again.
    Redo,
    /// Cut what is selected.
    Cut,
    /// Copy what is selected.
    Copy,
    /// Paste what was copied.
    Paste,
    /// Select everything.
    SelectAll,
    /// Give the file up, to be shown in the other place: a window or a tab.
    Move,
}

/// What the host asks of an editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// Close, asking its user about unsaved changes first.
    Close,
    /// Write the file.
    Save,
    /// Take up what is half done, such as a number being typed, as a change.
    Settle,
    /// Read the other files that it shows again.
    Reload,
    /// Show what is on this line of the file, counting from 1.
    ShowLine(usize),
    /// A command of the host's menu.
    Do(EditorCommand),
}

/// Where an editor is that can move from a window to a tab and back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    /// A window of its own.
    Window,
    /// A widget of the host's window.
    Tab,
}

/// Where an editor is, and what its host wants to know.
pub(crate) struct Placement {
    pub spot: Spot,
    /// Told that the editor gave its file up, to be shown in the other place.
    pub on_move: Box<dyn Fn()>,
    /// Told when the file gets or loses unsaved changes, or layers.
    pub on_dirty: Box<dyn Fn()>,
}

/// What closing an editor would lose, as of the last message.
#[derive(Clone)]
pub(crate) struct Flags {
    pub dirty: Rc<Cell<bool>>,
    pub layered: Rc<Cell<bool>>,
}

impl Flags {
    pub(crate) fn of(editor: &impl Editor) -> Flags {
        Flags {
            dirty: editor.dirty_flag(),
            layered: editor.layered_flag(),
        }
    }
}

/// An editor app that can run in a window of its own or in a widget.
pub(crate) trait Editor: App + 'static {
    /// Set while there are changes the file does not have.
    fn dirty_flag(&self) -> Rc<Cell<bool>>;

    /// Set while there are layers, which the file cannot keep.
    fn layered_flag(&self) -> Rc<Cell<bool>> {
        Rc::default()
    }

    /// The node that has the keyboard while nothing else of the editor needs it.
    fn canvas(&self) -> Option<WidgetId>;

    /// What makes the editor do what the host asks, one after the other. Nothing if it has
    /// no use for that.
    fn messages(ask: Ask) -> Vec<Self::Msg>;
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
            Slot::new(build(child), &mut outcome, Flags::of)
        })
        .map_err(EditorError::other)?;
    match outcome {
        Ok(flags) => {
            let open = handle.clone();
            let ask = move |ask| {
                A::messages(ask)
                    .into_iter()
                    .for_each(|msg| handle.send(msg))
            };
            Ok(EditorWindow::new(path, flags, move || open.is_open(), ask))
        }
        Err(error) => {
            handle.close();
            Err(error)
        }
    }
}
