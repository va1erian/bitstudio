//! `PaintApp` was written to be a whole program: its Quit ends the event loop.
//! [`PictureWindow`] stands between it and the window so that Quit only closes
//! the editor.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rivet_mir::Target;
use xui_core::app::{App, Ui};
use xui_core::backend::{Result, WidgetId};
use xui_core::widget::{TaskDialog, TaskDialogAction, TaskDialogIcon};
use xui_paint::view::{CanvasMsg, Command, Observer, PaintApp, Setup};
use xui_paint::{Msg, Storage};

use super::Picture;
use super::clipboard::DesktopClipboard;
use super::machines::machines;
use super::palettes::FolderPalettes;
use super::storage::FileStorage;
use crate::EditorError;
use crate::window::{Ask, Editor, EditorCommand, Placement, Spot};

/// What the window is asking.
#[derive(Clone, Copy)]
enum Question {
    /// What to do with unsaved changes before closing.
    Unsaved,
    /// Whether to close a saved picture whose layers the file does not have.
    Layers,
    /// What to do about a save that failed while closing.
    Failed,
    /// What to do about a file that changed on disk; `closing` closes the
    /// window once it is overwritten.
    Changed { closing: bool },
}

/// The app that edits one picture. An [`Asset`](crate::Asset) makes one in a window or in a
/// widget; [`PictureWindow::build`] makes one for a window the host already has.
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
    /// Set while the picture has layers, which the file cannot keep.
    layered: Rc<Cell<bool>>,
    /// What it edits, for the editor that may take its place.
    picture: Picture,
    /// `None` in a window it cannot leave.
    placement: Option<Placement>,
    /// Whether another editor has the picture now. This one is closing, and
    /// must not touch the file any more.
    left: bool,
}

impl PictureWindow {
    /// The window's size at 96 dpi.
    pub(crate) const SIZE: (f32, f32) = (900.0, 640.0);

    /// Builds the editor for the PNG at `path` in the window of `ui`.
    /// The colours are shown as `target` has them at first. `on_saved` is told
    /// the path after each successful save, of palettes too. Copies stay in
    /// this window; those of an [`Asset`](crate::Asset)'s editors go to the desktop's
    /// clipboard.
    pub fn build(
        ui: &mut Ui<Msg>,
        path: impl Into<PathBuf>,
        target: Target,
        on_saved: impl Fn(&Path) + 'static,
    ) -> std::result::Result<PictureWindow, EditorError> {
        let picture = Picture::open(path, target, on_saved)?;
        PictureWindow::create(ui, &picture, None).map_err(EditorError::other)
    }

    /// Builds the editor of `picture`, going on where another left off. What
    /// the picture has is taken up last, so a failure leaves it as it was.
    pub(crate) fn create(
        ui: &mut Ui<Msg>,
        picture: &Picture,
        placement: Option<Placement>,
    ) -> Result<PictureWindow> {
        ui.set_window_title(&format!("{} - Paint", picture.name()));
        let moved = picture.session.borrow().is_some();
        let observer = Rc::new(RefCell::new(Observer::default()));
        let setup = setup(picture, placement.as_ref()).with_observer(Rc::clone(&observer));
        let mut paint = PaintApp::build_with(ui, setup)?;
        let loaded = Rc::new(Cell::new(false));
        let flag = Rc::clone(&loaded);
        paint.on_opened(move || flag.set(true));
        if !moved {
            ui.emit(Msg::Open);
            if placement.is_some() {
                paint.set_system_clipboard(Rc::new(DesktopClipboard::default()));
            }
        }
        let mut window = PictureWindow {
            paint,
            storage: Rc::clone(&picture.storage),
            observer,
            loaded,
            unfitted: !moved,
            prompt: None,
            dirty: Rc::default(),
            layered: Rc::default(),
            picture: picture.clone(),
            placement: None,
            left: false,
        };
        if moved {
            window.refresh_dirty();
        }
        // The host asks for the state it starts with; it is told of changes.
        window.placement = placement;
        Ok(window)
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
        self.paint.model().save_bytes().ok()
    }

    fn refresh_dirty(&mut self) {
        let model = self.paint.model();
        let pending = model.is_floating();
        let layered = model.layers_note().is_some();
        let changed = self
            .encoded()
            .is_none_or(|bytes| self.storage.differs(&bytes));
        self.set_flags(pending || changed, layered);
    }

    fn set_flags(&self, dirty: bool, layered: bool) {
        let before = (self.dirty.replace(dirty), self.layered.replace(layered));
        let changed = before != (dirty, layered);
        if let Some(placement) = self.placement.as_ref().filter(|_| changed) {
            (placement.on_dirty)();
        }
    }

    /// Gives the picture up to an editor in the other place, and closes.
    fn move_away(&mut self, ui: &mut Ui<Msg>) {
        let Some(placement) = &self.placement else {
            return;
        };
        let session = self.paint.leave(ui);
        *self.picture.session.borrow_mut() = Some(session);
        self.left = true;
        (placement.on_move)();
        ui.close();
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
        let layers = self.paint.model().layers_note();
        match (self.dirty.get(), layers) {
            (true, layers) => {
                let name = self.picture.name();
                let message = format!("{name} has unsaved changes. {}", layers.unwrap_or_default());
                self.ask(ui, Question::Unsaved, "Save changes?", message.trim_end());
            }
            (false, Some(layers)) => {
                self.ask(ui, Question::Layers, "Drop the layers?", &layers);
            }
            (false, None) => ui.close(),
        }
    }

    fn ask(&mut self, ui: &mut Ui<Msg>, question: Question, title: &str, message: &str) {
        let commands: &[&str] = match question {
            Question::Unsaved => &["Save", "Don't Save"],
            Question::Layers => &["Drop layers"],
            Question::Failed => &["Try again", "Don't Save"],
            Question::Changed { .. } => &["Overwrite", "Reload"],
        };
        let dialog = TaskDialog::new(ui, title, message).and_then(|dialog| {
            let dialog = dialog.icon(TaskDialogIcon::Warning);
            commands.iter().try_fold(dialog, |d, text| d.command(text))
        });
        match dialog {
            Ok(dialog) => {
                let dialog = dialog.on_action(|action| Some(Msg::Unsaved(action)));
                dialog.open();
                self.prompt = Some((question, dialog));
            }
            // Without a way to ask, keeping the window open loses nothing.
            Err(error) => ui.set_window_title(&format!("{} - {error}", self.picture.name())),
        }
    }

    /// Asks what to do if the last save found the file changed.
    fn ask_if_changed(&mut self, ui: &mut Ui<Msg>, closing: bool) -> bool {
        let changed = self.storage.take_conflict();
        if changed {
            let message = format!("Another program changed {}.", self.picture.name());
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
            (Question::Unsaved | Question::Layers | Question::Failed, _) => {
                self.set_flags(false, false);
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
            (Question::Changed { .. }, _) => self.forward(Msg::Open, ui),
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
                self.set_flags(false, false);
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
        if self.left {
            return;
        }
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
        if msg == Msg::Move {
            self.move_away(ui);
            return;
        }
        self.forward(msg, ui);
    }
}

/// What the paint app is built with for `picture`.
fn setup(picture: &Picture, placement: Option<&Placement>) -> Setup {
    let palettes = FolderPalettes::beside(picture.path(), picture.storage.on_saved());
    let storage: Rc<dyn Storage> = picture.storage.clone();
    let spot = placement.map(|placement| placement.spot);
    let setup = Setup::new(storage)
        .with_palettes(Rc::new(palettes))
        .with_machines(machines(picture.target))
        .with_session(Rc::clone(&picture.session));
    match spot {
        Some(Spot::Tab) => setup.with_move("&Detach to a Window"),
        Some(Spot::Window) => setup.with_move("Attac&h as a Tab"),
        None => setup,
    }
}

impl Editor for PictureWindow {
    fn dirty_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.dirty)
    }

    fn layered_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.layered)
    }

    fn canvas(&self) -> Option<WidgetId> {
        Some(self.paint.canvas().id())
    }

    fn messages(ask: Ask) -> Vec<Msg> {
        match ask {
            Ask::Close => vec![Msg::Quit],
            // Pasted or moved pixels become part of the picture first.
            Ask::Save => vec![Msg::FloatCommit, Msg::Save],
            Ask::Do(command) => vec![match command {
                EditorCommand::Undo => Msg::Undo,
                EditorCommand::Redo => Msg::Redo,
                EditorCommand::Cut => Msg::Command(Command::Cut),
                EditorCommand::Copy => Msg::Command(Command::Copy),
                EditorCommand::Paste => Msg::Command(Command::Paste),
                EditorCommand::SelectAll => Msg::Command(Command::SelectAll),
                EditorCommand::Move => Msg::Move,
            }],
            // What floats is an unsaved change already, and a picture shows no other file.
            Ask::Settle | Ask::Reload | Ask::ShowLine(_) => Vec::new(),
        }
    }
}
