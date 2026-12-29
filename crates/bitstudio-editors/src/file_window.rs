//! The editor of one text file, in a window of its own or in a tab: a map, a level or a mesh.
//!
//! It asks what to do with unsaved changes, and with a file that another program
//! wrote. What is edited, and how, is the matter of its [`FileView`].

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use xui_core::app::{App, Ui};
use xui_core::arrange::{Align, Layout, button, row};
use xui_core::backend::{Result, WidgetId};
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};

use crate::EditorError;
use crate::project::file_name;
use crate::window::{Ask, Editor, EditorCommand, Placement, Spot};

/// How often the window looks at its file. Another program writes it while
/// this window is in the background, where no input says so.
const CHECK_MS: u32 = 1000;

/// What a [`FileWindow`] shows: the editor of one file.
///
/// The failures of [`save`](FileView::save) and its like are also in the editor's status bar.
pub trait FileView: Sized + 'static {
    /// The file, read and ready to be edited.
    type File: 'static;
    /// The file while it is edited, with all that an editor must know to go on where another
    /// left off. The clones share it.
    type Work: Clone + 'static;
    /// What the editor's widgets ask of it.
    type Msg: Copy + 'static;

    /// What the title of the window says after the name of the file.
    const KIND: &'static str;
    /// Reads the project's pictures and code again, after they changed on disk.
    const RELOAD: Self::Msg;
    /// Writes the file.
    const SAVE: Self::Msg;

    /// Begins to edit `file`. `on_saved` is told the path after each save.
    fn begin(file: Self::File, on_saved: impl Fn(&Path) + 'static) -> Self::Work;

    /// The editor that goes on with `work`, and its layout, for a window of this `dpi`.
    /// `corner` is a button of the window's for the end of the first bar.
    fn open(
        work: Self::Work,
        dpi: u32,
        corner: Option<Layout<WindowMsg<Self::Msg>>>,
    ) -> (Self, Layout<WindowMsg<Self::Msg>>);

    /// Where the file is.
    fn path(&self) -> &Path;

    /// The node that what is edited is drawn on.
    fn canvas(&self) -> Option<WidgetId>;

    /// What a key asks for.
    fn shortcut(key: Key, modifiers: Modifiers) -> Option<Self::Msg>;

    /// Whether the widget that has the keyboard uses the key of a shortcut itself: to write, or
    /// to move in a text or a list.
    fn takes_key(&self, msg: Self::Msg, ui: &ViewUi<Self>) -> bool;

    /// What a command of the host's menu asks for.
    fn command(command: EditorCommand) -> Option<Self::Msg>;

    /// What shows what is on a line of the file, counting from 1.
    fn show_line(line: usize) -> Self::Msg;

    /// Acts on `msg` and brings the widgets up to date.
    fn update(&mut self, msg: Self::Msg, ui: &ViewUi<Self>);

    /// Brings the widgets up to date.
    fn sync(&mut self, ui: &ViewUi<Self>);

    /// Whether what is edited differs from the file.
    fn has_unsaved_changes(&self) -> bool;

    /// Takes what is being typed.
    fn finish_typing(&self, ui: &ViewUi<Self>);

    /// Ends what the pointer is doing, as it is not here any more.
    fn let_go(&self);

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
    /// The editor has its place and knows its size.
    Placed,
    /// Time to see whether another program changed the file.
    CheckFile,
    /// Take what is being typed, as something else is about to happen.
    Settle,
    /// Give the file up, to be shown in the other place.
    Move,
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

/// The app around an editor. An [`Asset`](crate::Asset) makes one in a window or in a tab;
/// [`FileWindow::build`] makes one for a window the host already has.
pub struct FileWindow<V: FileView> {
    view: V,
    prompt: Option<(Question, TaskDialog<WindowMsg<V::Msg>>)>,
    dirty: Rc<Cell<bool>>,
    name: String,
    /// `None` in a window it cannot leave.
    placement: Option<Placement>,
    /// Whether another editor has the file now. This one is closing, and must not touch it
    /// any more.
    left: bool,
}

impl<V: FileView> FileWindow<V> {
    /// The window's size at 96 dpi.
    pub(crate) const SIZE: (f32, f32) = (1100.0, 720.0);

    /// Builds the editor of `file` in the window of `ui`. `on_saved` is told
    /// the path after each save.
    pub fn build(
        ui: &mut ViewUi<V>,
        file: V::File,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<FileWindow<V>> {
        FileWindow::create(ui, &V::begin(file, on_saved), None)
    }

    /// Builds the editor that goes on with `work`.
    pub(crate) fn create(
        ui: &mut ViewUi<V>,
        work: &V::Work,
        placement: Option<Placement>,
    ) -> Result<FileWindow<V>> {
        let corner = placement
            .as_ref()
            .map(|placement| move_button(placement.spot, WindowMsg::Move));
        let (mut view, layout) = V::open(work.clone(), ui.dpi(), corner);
        ui.root(layout)?;
        ui.on_close(|| Some(WindowMsg::Close));
        ui.every(CHECK_MS, WindowMsg::CheckFile);
        ui.on_key(|key, modifiers| V::shortcut(key, modifiers).map(WindowMsg::Shortcut));
        view.sync(ui);
        // A tab gets its size only after it was built.
        ui.emit(WindowMsg::Placed);
        let window = FileWindow {
            dirty: Rc::new(Cell::new(view.has_unsaved_changes())),
            name: file_name(view.path()),
            view,
            prompt: None,
            placement,
            left: false,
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
            if let Some(placement) = &self.placement {
                (placement.on_dirty)();
            }
        }
    }

    /// Gives the file up to an editor in the other place, and closes.
    fn move_away(&mut self, ui: &mut ViewUi<V>) {
        let Some(placement) = &self.placement else {
            return;
        };
        self.view.finish_typing(ui);
        self.view.let_go();
        self.left = true;
        (placement.on_move)();
        ui.close();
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
        if self.left {
            return;
        }
        if self.prompt.is_some() {
            if let WindowMsg::Answer(action) = msg {
                self.answer(ui, action);
            }
            return;
        }
        match msg {
            WindowMsg::Shortcut(msg) if self.view.takes_key(msg, ui) => {}
            WindowMsg::View(msg) | WindowMsg::Shortcut(msg) => {
                self.view.update(msg, ui);
                self.follow_changes(ui);
                if self.view.take_conflict() {
                    self.ask_changed(ui, false);
                }
            }
            WindowMsg::Placed => self.view.sync(ui),
            WindowMsg::CheckFile => {
                self.view.check_file(ui);
                self.follow_changes(ui);
            }
            WindowMsg::Settle => {
                self.view.finish_typing(ui);
                self.view.sync(ui);
                self.follow_changes(ui);
            }
            WindowMsg::Move => self.move_away(ui),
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

    fn canvas(&self) -> Option<WidgetId> {
        self.view.canvas()
    }

    fn messages(ask: Ask) -> Vec<WindowMsg<V::Msg>> {
        let asked = match ask {
            Ask::Close => Some(WindowMsg::Close),
            Ask::Settle => Some(WindowMsg::Settle),
            Ask::Reload => Some(WindowMsg::View(V::RELOAD)),
            Ask::ShowLine(line) => Some(WindowMsg::View(V::show_line(line))),
            Ask::Save => Some(WindowMsg::View(V::SAVE)),
            Ask::Do(EditorCommand::Move) => Some(WindowMsg::Move),
            Ask::Do(command) => V::command(command).map(WindowMsg::View),
        };
        asked.into_iter().collect()
    }
}

/// The button that moves an editor out of this place, which sends `msg`.
pub(crate) fn move_button<M: Clone + 'static>(spot: Spot, msg: M) -> Layout<M> {
    let (text, tip) = match spot {
        Spot::Tab => ("Detach", "Give it a window of its own"),
        Spot::Window => ("As a tab", "Show it in the main window"),
    };
    let button = button(text).tooltip(tip).on_click(msg);
    row().align(Align::Center).child(button)
}
