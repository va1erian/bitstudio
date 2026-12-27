//! The editor of one text file in a window of its own: a map or a level.
//!
//! The window asks what to do with unsaved changes, and with a file that another program
//! wrote. What is edited, and how, is the matter of its [`FileView`].

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use xui_core::Dip;
use xui_core::app::{App, Ui};
use xui_core::arrange::Layout;
use xui_core::backend::{PlatformSpec, Result};
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};

use crate::project::file_name;
use crate::window::{Editor, open_editor};
use crate::{EditorError, EditorWindow};

/// The window's size at 96 dpi.
const SIZE: (f32, f32) = (1100.0, 720.0);

/// How often the window looks at its file. Another program writes it while
/// this window is in the background, where no input says so.
const CHECK_MS: u32 = 1000;

/// What a [`FileWindow`] shows: the editor of one file.
///
/// The failures of [`save`](FileView::save) and its like are also in the editor's status bar.
pub trait FileView: Sized + 'static {
    /// The file, read and ready to be edited.
    type File: 'static;
    /// What the editor's widgets ask of it.
    type Msg: Copy + 'static;

    /// What the title of the window says after the name of the file.
    const KIND: &'static str;
    /// Reads the project's pictures and code again, after they changed on disk.
    const RELOAD: Self::Msg;

    /// Where the file is.
    fn path(file: &Self::File) -> &Path;

    /// The editor of `file` and its layout, for a window of this `dpi`. `on_saved` is told
    /// the path after each save.
    fn open(
        file: Self::File,
        dpi: u32,
        on_saved: impl Fn(&Path) + 'static,
    ) -> (Self, Layout<WindowMsg<Self::Msg>>);

    /// What a key asks for.
    fn shortcut(key: Key, modifiers: Modifiers) -> Option<Self::Msg>;

    /// Whether the key of a shortcut also writes, or moves in a text.
    fn also_types(msg: Self::Msg) -> bool;

    /// What shows what is on a line of the file, counting from 1.
    fn show_line(line: usize) -> Self::Msg;

    /// Acts on `msg` and brings the widgets up to date.
    fn update(&mut self, msg: Self::Msg, ui: &ViewUi<Self>);

    /// Brings the widgets up to date.
    fn sync(&mut self, ui: &ViewUi<Self>);

    /// Whether what is edited differs from the file.
    fn has_unsaved_changes(&self) -> bool;

    /// Whether the keyboard writes into a field.
    fn is_typing(&self, ui: &ViewUi<Self>) -> bool;

    /// Takes what is being typed.
    fn finish_typing(&self, ui: &ViewUi<Self>);

    /// Writes the file, unless another program changed it.
    fn save(&mut self) -> std::result::Result<(), EditorError>;

    /// Writes the file whatever it holds now.
    fn overwrite(&mut self) -> std::result::Result<(), EditorError>;

    /// Whether a save was refused since the last call because the file had changed.
    fn take_conflict(&mut self) -> bool;

    /// Takes up the file as it is now, giving up all changes.
    fn reload(&mut self, ui: &ViewUi<Self>) -> std::result::Result<(), EditorError>;

    /// Takes it up if that loses nothing.
    fn check_file(&mut self, ui: &ViewUi<Self>);
}

/// The [`Ui`] of the window that an editor is in.
pub type ViewUi<V> = Ui<WindowMsg<<V as FileView>::Msg>>;

/// The messages of an editor's window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMsg<T> {
    /// The editor's own.
    View(T),
    /// A key of the editor's, which a field with the keyboard may need.
    Shortcut(T),
    /// Time to see whether another program changed the file.
    CheckFile,
    /// The window's close button.
    Close,
    /// The answer to the open question. "Save changes?": command 0 saves, 1
    /// discards. "The file has changed": command 0 overwrites, 1 reloads.
    Answer(TaskDialogAction),
}

/// What the window is asking.
#[derive(Clone, Copy)]
enum Question {
    /// What to do with unsaved changes before closing.
    Unsaved,
    /// What to do about a save that failed while closing.
    Failed,
    /// What to do about a file that changed on disk; `closing` closes the
    /// window once it is overwritten.
    Changed { closing: bool },
}

/// The app of an editor's window. [`open_file`] makes one in a secondary window;
/// [`FileWindow::build`] makes one for a window the host already has.
pub struct FileWindow<V: FileView> {
    view: V,
    prompt: Option<(Question, TaskDialog<WindowMsg<V::Msg>>)>,
    dirty: Rc<Cell<bool>>,
    name: String,
}

impl<V: FileView> FileWindow<V> {
    /// Builds the editor of `file` in the window of `ui`. `on_saved` is told
    /// the path after each save.
    pub fn build(
        ui: &mut ViewUi<V>,
        file: V::File,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<FileWindow<V>> {
        let name = file_name(V::path(&file));
        let (mut view, layout) = V::open(file, ui.dpi(), on_saved);
        ui.root(layout)?;
        ui.on_close(|| Some(WindowMsg::Close));
        ui.every(CHECK_MS, WindowMsg::CheckFile);
        ui.on_key(|key, modifiers| V::shortcut(key, modifiers).map(WindowMsg::Shortcut));
        view.sync(ui);
        let window = FileWindow {
            view,
            prompt: None,
            dirty: Rc::new(Cell::new(false)),
            name,
        };
        window.retitle(ui);
        Ok(window)
    }

    /// The editor in the window.
    pub fn view(&self) -> &V {
        &self.view
    }

    fn retitle(&self, ui: &ViewUi<V>) {
        let star = if self.dirty.get() { "*" } else { "" };
        ui.set_window_title(&format!("{}{star} - {}", self.name, V::KIND));
    }

    fn follow_changes(&mut self, ui: &ViewUi<V>) {
        let dirty = self.view.has_unsaved_changes();
        if self.dirty.replace(dirty) != dirty {
            self.retitle(ui);
        }
    }

    fn ask(&mut self, ui: &mut ViewUi<V>, question: Question, title: &str, message: &str) {
        let commands = match question {
            Question::Unsaved => ["Save", "Don't Save"],
            Question::Failed => ["Try again", "Don't Save"],
            Question::Changed { .. } => ["Overwrite", "Reload"],
        };
        let dialog = TaskDialog::new(ui, title, message)
            .and_then(|dialog| dialog.icon(TaskDialogIcon::Warning).command(commands[0]))
            .and_then(|dialog| dialog.command(commands[1]));
        match dialog {
            Ok(dialog) => {
                let dialog = dialog.on_action(|action| Some(WindowMsg::Answer(action)));
                dialog.open();
                self.prompt = Some((question, dialog));
            }
            // Without a way to ask, keeping the window open loses nothing.
            Err(error) => ui.set_window_title(&format!("{} - {error}", self.name)),
        }
    }

    fn ask_changed(&mut self, ui: &mut ViewUi<V>, closing: bool) {
        let message = format!("Another program changed {}.", self.name);
        let question = Question::Changed { closing };
        self.ask(ui, question, "The file has changed", &message);
    }

    /// What became of a save: closes if that was waiting for it, or asks.
    fn saved(
        &mut self,
        ui: &mut ViewUi<V>,
        result: std::result::Result<(), EditorError>,
        closing: bool,
    ) {
        match result {
            Ok(()) if closing => {
                self.dirty.set(false);
                ui.close();
            }
            Ok(()) => {
                self.view.sync(ui);
                self.follow_changes(ui);
            }
            Err(error) => {
                self.view.sync(ui);
                if self.view.take_conflict() {
                    self.ask_changed(ui, closing);
                } else if closing {
                    let message = error.to_string();
                    self.ask(ui, Question::Failed, "Could not save", &message);
                }
                // Otherwise the status bar says so, and nothing closes.
            }
        }
    }

    fn answer(&mut self, ui: &mut ViewUi<V>, action: TaskDialogAction) {
        let Some((question, prompt)) = self.prompt.take() else {
            return;
        };
        prompt.close();
        match (question, action) {
            (_, TaskDialogAction::Cancel) => {}
            (Question::Unsaved | Question::Failed, TaskDialogAction::Command(0)) => {
                let result = self.view.save();
                self.saved(ui, result, true);
            }
            (Question::Unsaved | Question::Failed, _) => {
                self.dirty.set(false);
                ui.close();
            }
            (Question::Changed { closing }, TaskDialogAction::Command(0)) => {
                let result = self.view.overwrite();
                self.saved(ui, result, closing);
            }
            (Question::Changed { .. }, _) => {
                // A failure is shown in the status bar.
                let _ = self.view.reload(ui);
                self.follow_changes(ui);
            }
        }
    }
}

impl<V: FileView> App for FileWindow<V> {
    type Msg = WindowMsg<V::Msg>;

    fn update(&mut self, msg: WindowMsg<V::Msg>, ui: &mut ViewUi<V>) {
        if self.prompt.is_some() {
            if let WindowMsg::Answer(action) = msg {
                self.answer(ui, action);
            }
            return;
        }
        match msg {
            // Letters, arrows and Delete are for the text being typed.
            WindowMsg::Shortcut(msg) if V::also_types(msg) && self.view.is_typing(ui) => {}
            WindowMsg::View(msg) | WindowMsg::Shortcut(msg) => {
                self.view.update(msg, ui);
                self.follow_changes(ui);
                if self.view.take_conflict() {
                    self.ask_changed(ui, false);
                }
            }
            WindowMsg::CheckFile => {
                self.view.check_file(ui);
                self.follow_changes(ui);
            }
            WindowMsg::Close => {
                self.view.finish_typing(ui);
                if self.view.has_unsaved_changes() {
                    let message = format!("{} has unsaved changes.", self.name);
                    self.ask(ui, Question::Unsaved, "Save changes?", &message);
                } else {
                    ui.close();
                }
            }
            WindowMsg::Answer(_) => {}
        }
    }
}

impl<V: FileView> Editor for FileWindow<V> {
    fn dirty_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.dirty)
    }

    fn close_message() -> WindowMsg<V::Msg> {
        WindowMsg::Close
    }

    fn line_message(line: usize) -> Option<WindowMsg<V::Msg>> {
        Some(WindowMsg::View(V::show_line(line)))
    }

    fn reload_message() -> Option<WindowMsg<V::Msg>> {
        Some(WindowMsg::View(V::RELOAD))
    }
}

/// Opens the editor of `file` in a window of its own. After each save `on_saved` is told the
/// path.
pub(crate) fn open_file<M: 'static, V: FileView>(
    ui: &Ui<M>,
    file: V::File,
    on_saved: impl Fn(&Path) + 'static,
) -> std::result::Result<EditorWindow, EditorError> {
    let path = V::path(&file).to_owned();
    let title = format!("{} - {}", file_name(&path), V::KIND);
    let spec = PlatformSpec::new(title).size(Dip(SIZE.0), Dip(SIZE.1));
    open_editor(ui, spec, path, move |child| {
        FileWindow::<V>::build(child, file, on_saved).map_err(EditorError::other)
    })
}
