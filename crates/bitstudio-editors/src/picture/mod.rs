//! The picture editor: `xui-paint`'s [`PaintApp`] bound to one PNG file.
//!
//! `PaintApp` was written to be a whole program: its Quit ends the event loop,
//! and it can start new pictures. [`PictureWindow`] stands between it and the
//! window so that Quit only closes this window and Save always means this file.

mod clipboard;
mod storage;

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::Dip;
use xui_core::app::{App, Ui};
use xui_core::backend::PlatformSpec;
use xui_core::backend::Result;
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};
use xui_paint::model::{Format, Model};
use xui_paint::view::{CanvasMsg, Observer, PaintApp, Report, Setup, menu_item};
use xui_paint::{Msg, Storage};

use self::clipboard::DesktopClipboard;
use self::storage::{FileStorage, OnSaved};
use crate::window::{Editor, open_editor};
use crate::{EditorError, EditorWindow};

/// The window's size at 96 dpi.
const SIZE: (f32, f32) = (900.0, 640.0);

/// Menu rows that would turn the window to another picture.
const NO_ROWS: [Msg; 3] = [Msg::New, Msg::NewTransparent, Msg::SaveAs];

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

/// The app of a picture editor window. [`open_picture`] makes one in a
/// secondary window; [`PictureWindow::build`] makes one for a window the host
/// already has.
pub struct PictureWindow {
    paint: PaintApp,
    storage: Rc<FileStorage>,
    /// What `PaintApp` last reported about itself.
    observer: Rc<RefCell<Observer>>,
    /// Set when a picture has just been read from the file.
    loaded: Rc<Cell<bool>>,
    /// Whether the picture has yet to be zoomed to fit the window.
    unfitted: bool,
    /// The open question about unsaved changes.
    prompt: Option<(Question, TaskDialog<Msg>)>,
    dirty: Rc<Cell<bool>>,
    name: String,
}

impl PictureWindow {
    /// Builds the editor for the PNG at `path` in the window of `ui`.
    /// `on_saved` is told the path after each successful save. Copies stay in
    /// this window; those of [`open_picture`] go to the desktop's clipboard.
    pub fn build(
        ui: &mut Ui<Msg>,
        path: impl Into<PathBuf>,
        on_saved: impl Fn(&Path) + 'static,
    ) -> std::result::Result<PictureWindow, EditorError> {
        let path = path.into();
        check_readable(&path)?;
        PictureWindow::create(ui, path, Rc::new(on_saved)).map_err(EditorError::other)
    }

    fn create(ui: &mut Ui<Msg>, path: PathBuf, on_saved: OnSaved) -> Result<PictureWindow> {
        let name = file_name(&path);
        ui.set_window_title(&format!("{name} - Paint"));
        let storage = Rc::new(FileStorage::new(path, on_saved));
        let observer = Rc::new(RefCell::new(Observer::default()));
        let shared: Rc<dyn Storage> = storage.clone();
        let setup = Setup::new(shared).with_observer(Rc::clone(&observer));
        let mut paint = PaintApp::build_with(ui, setup)?;
        let loaded = Rc::new(Cell::new(false));
        let flag = Rc::clone(&loaded);
        paint.set_reporter(move |report| {
            if matches!(report, Report::Opened { .. }) {
                flag.set(true);
            }
        });
        ui.emit(Msg::OpenStartup);
        Ok(PictureWindow {
            paint,
            storage,
            observer,
            loaded,
            unfitted: true,
            prompt: None,
            dirty: Rc::new(Cell::new(false)),
            name,
        })
    }

    /// What the paint editor shows: tool, zoom, history and layers.
    pub fn observer(&self) -> Rc<RefCell<Observer>> {
        Rc::clone(&self.observer)
    }

    /// Whether the picture differs from its file, as of the last message.
    pub fn has_unsaved_changes(&self) -> bool {
        self.dirty.get()
    }

    /// The picture as the file would hold it.
    fn encoded(&self) -> Option<Vec<u8>> {
        self.paint.model().save_bytes(Format::Png).ok()
    }

    fn refresh_dirty(&mut self) {
        let model: &Model = self.paint.model();
        let pending = model.is_floating() || model.is_editing_text();
        let changed = self
            .encoded()
            .is_none_or(|bytes| self.storage.differs(&bytes));
        self.dirty.set(pending || changed);
    }

    /// Zooms so the picture fills the window, on a whole number of screen
    /// pixels per picture pixel when it is enlarged.
    fn fit(&mut self, ui: &mut Ui<Msg>) {
        // A new window has not laid out yet when its first messages arrive.
        ui.relayout();
        self.paint.canvas().zoom_fit();
        let percent = self.paint.canvas().zoom_percent();
        if percent > 100 && !percent.is_multiple_of(100) {
            self.paint.canvas().zoom_out();
        }
        // Tells the paint app its view changed, so its status bar follows.
        self.paint.update(Msg::Canvas(CanvasMsg::View), ui);
    }

    fn close_requested(&mut self, ui: &mut Ui<Msg>) {
        self.refresh_dirty();
        if !self.dirty.get() {
            ui.close();
            return;
        }
        let message = format!("{} has unsaved changes.", self.name);
        self.ask(ui, Question::Unsaved, "Save changes?", &message);
    }

    fn ask(&mut self, ui: &mut Ui<Msg>, question: Question, title: &str, message: &str) {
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
                let dialog = dialog.on_action(|action| Some(Msg::Unsaved(action)));
                dialog.open();
                self.prompt = Some((question, dialog));
            }
            // Without a way to ask, keeping the window open loses nothing.
            Err(error) => ui.set_window_title(&format!("{} - {error}", self.name)),
        }
    }

    /// Asks what to do if the last save found the file changed.
    fn ask_if_changed(&mut self, ui: &mut Ui<Msg>, closing: bool) -> bool {
        let changed = self.storage.take_conflict();
        if changed {
            let message = format!("Another program changed {}.", self.name);
            let question = Question::Changed { closing };
            self.ask(ui, question, "The file has changed", &message);
        }
        changed
    }

    /// The open question was answered.
    fn answer(&mut self, ui: &mut Ui<Msg>, action: TaskDialogAction) {
        let Some((question, prompt)) = self.prompt.take() else {
            return;
        };
        prompt.close();
        match (question, action) {
            (_, TaskDialogAction::Cancel) => {}
            (Question::Unsaved | Question::Failed, TaskDialogAction::Command(0)) => {
                self.save_and_close(ui)
            }
            (Question::Unsaved | Question::Failed, _) => {
                self.dirty.set(false);
                ui.close();
            }
            (Question::Changed { closing }, TaskDialogAction::Command(0)) => {
                self.storage.force_next();
                if closing {
                    self.save_and_close(ui);
                } else {
                    self.forward(Msg::Save, ui);
                    // Not left for a later save, should this one not happen.
                    self.storage.cancel_force();
                }
            }
            // The paint app reads the file again, as it did at start-up.
            (Question::Changed { .. }, _) => self.forward(Msg::OpenStartup, ui),
        }
    }

    fn save_and_close(&mut self, ui: &mut Ui<Msg>) {
        // Pasted or moved pixels become part of the picture first.
        self.paint.update(Msg::FloatCommit, ui);
        let saved = self
            .encoded()
            .ok_or_else(|| "the picture is too large to encode".to_string())
            .and_then(|bytes| self.storage.save(&bytes));
        match saved {
            Ok(()) => {
                self.dirty.set(false);
                ui.close();
            }
            Err(error) => {
                if !self.ask_if_changed(ui, true) {
                    self.ask(ui, Question::Failed, "Could not save", &error);
                }
            }
        }
    }

    /// Hands `msg` to the paint app and follows what it did.
    fn forward(&mut self, msg: Msg, ui: &mut Ui<Msg>) {
        self.paint.update(msg, ui);
        let menu = self.paint.menu();
        for row in NO_ROWS.into_iter().filter_map(menu_item) {
            menu.set_enabled(row, false);
        }
        if self.loaded.take() {
            self.storage.accept_loaded();
            if let Some(bytes) = self.encoded() {
                self.storage.set_saved(bytes);
            }
            if std::mem::take(&mut self.unfitted) {
                self.fit(ui);
            }
        }
        // Encoding the picture on every step of a stroke would slow drawing.
        let drawing = matches!(msg, Msg::Canvas(CanvasMsg::Move { .. } | CanvasMsg::View));
        if !drawing {
            self.refresh_dirty();
        }
        self.ask_if_changed(ui, false);
    }
}

impl App for PictureWindow {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ui: &mut Ui<Msg>) {
        if self.prompt.is_some() {
            match msg {
                Msg::Unsaved(action) => self.answer(ui, action),
                Msg::Canvas(CanvasMsg::Cancel | CanvasMsg::View) => self.paint.update(msg, ui),
                _ => {}
            }
            return;
        }
        // Never forwarded: `PaintApp` would end the whole event loop.
        if msg == Msg::Quit {
            self.close_requested(ui);
            return;
        }
        if NO_ROWS.contains(&msg) {
            return;
        }
        self.forward(msg, ui);
    }
}

/// Fails when `path` is not a picture the editor can read, so that the editor
/// never opens a blank picture that Save would write over it.
fn check_readable(path: &Path) -> std::result::Result<(), EditorError> {
    let bytes = std::fs::read(path).map_err(|error| EditorError::file(path, error))?;
    match Model::new(1, 1).open_bytes(&bytes) {
        Ok(Format::Png) => Ok(()),
        // Save writes PNG, which must not replace a file of another kind.
        Ok(_) => Err(EditorError::file(path, "this is not a PNG file")),
        Err(error) => Err(EditorError::file(path, error)),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

impl Editor for PictureWindow {
    fn dirty_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.dirty)
    }

    fn close_message() -> Msg {
        Msg::Quit
    }
}

/// Opens the PNG at `path` in a paint window of its own. Save writes it back,
/// alpha kept, and then tells `on_saved`.
pub fn open_picture<M: 'static>(
    ui: &Ui<M>,
    path: impl Into<PathBuf>,
    on_saved: impl Fn(&Path) + 'static,
) -> std::result::Result<EditorWindow, EditorError> {
    let path = path.into();
    check_readable(&path)?;
    let spec =
        PlatformSpec::new(format!("{} - Paint", file_name(&path))).size(Dip(SIZE.0), Dip(SIZE.1));
    let file = path.clone();
    open_editor(ui, spec, path, move |child| {
        let mut window =
            PictureWindow::create(child, file, Rc::new(on_saved)).map_err(EditorError::other)?;
        window
            .paint
            .set_system_clipboard(Rc::new(DesktopClipboard::default()));
        Ok(window)
    })
}
