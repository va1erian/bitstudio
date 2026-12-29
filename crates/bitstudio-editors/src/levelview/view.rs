//! [`LevelView`]: the level editor as a piece of a window's layout.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use rivet_space::Level;
use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{StatusBar, ToggleButton};

use super::fields::PlacedMsg;
use super::file::LevelFile;
use super::layout::{self, Handles};
use super::numbers::Number;
use super::settings::SettingMsg;
use super::state::State;
use crate::level::{Budget, SNAPS, Tool};
use crate::project::OpenFile;
use crate::widgets::{Pointer, capture};

/// What the level editor's widgets ask of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelMsg {
    /// Choose a tool.
    Tool(Tool),
    /// Take the last change back.
    Undo,
    /// Do it again.
    Redo,
    /// Write the file.
    Save,
    /// Show the fog, or all that is there.
    Fog(bool),
    /// Show squares around what is chosen or placed.
    Grid(bool),
    /// Show the edges of a game's picture.
    Frame(bool),
    /// Choose where things snap to, by its place in [`SNAPS`].
    Snap(usize),
    /// Look at what is chosen, or at all of the level.
    Show,
    /// Look down on it.
    LookDown,
    /// Walk so many units to the right, up and forward.
    Go([i32; 3]),
    /// Move what is chosen by so many steps to the right, up and away.
    Nudge([i32; 3]),
    /// Turn it by an eighth of a full turn.
    Turn,
    /// Take it away.
    Delete,
    /// Choose nothing.
    Deselect,
    /// Place what is in this row of the list from now on.
    Stock(usize),
    /// Something of the fields of what is placed.
    Placed(PlacedMsg),
    /// Something of the light and the fog.
    Setting(SettingMsg),
    /// Read the project again, after it changed on disk, and the level too if it has no
    /// unsaved changes.
    Reload,
    /// Choose what is on this line of the level's file, counting from 1, and look at it.
    ShowLine(usize),
    /// The pointer did something on the level.
    Canvas(Pointer),
}

/// The keyboard shortcuts of the level editor: Ctrl+S, Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z; C, P
/// and L for the tools; W, A, S, D, Q and E to walk; the arrow keys, page up and page down to
/// move what is chosen, R to turn it, F to look at it, Delete and Escape.
pub fn level_shortcut(key: Key, modifiers: Modifiers) -> Option<LevelMsg> {
    if modifiers.alt || modifiers.win {
        return None;
    }
    if modifiers.ctrl {
        return match key {
            Key::S => Some(LevelMsg::Save),
            Key::Z if modifiers.shift => Some(LevelMsg::Redo),
            Key::Z => Some(LevelMsg::Undo),
            Key::Y => Some(LevelMsg::Redo),
            _ => None,
        };
    }
    Some(match key {
        Key::C => LevelMsg::Tool(Tool::Choose),
        Key::P => LevelMsg::Tool(Tool::Place),
        Key::L => LevelMsg::Tool(Tool::Light),
        Key::W => LevelMsg::Go([0, 0, 1]),
        Key::S => LevelMsg::Go([0, 0, -1]),
        Key::A => LevelMsg::Go([-1, 0, 0]),
        Key::D => LevelMsg::Go([1, 0, 0]),
        Key::Q => LevelMsg::Go([0, -1, 0]),
        Key::E => LevelMsg::Go([0, 1, 0]),
        Key::LEFT => LevelMsg::Nudge([-1, 0, 0]),
        Key::RIGHT => LevelMsg::Nudge([1, 0, 0]),
        Key::UP => LevelMsg::Nudge([0, 0, 1]),
        Key::DOWN => LevelMsg::Nudge([0, 0, -1]),
        Key::PAGE_UP => LevelMsg::Nudge([0, 1, 0]),
        Key::PAGE_DOWN => LevelMsg::Nudge([0, -1, 0]),
        Key::R => LevelMsg::Turn,
        Key::F => LevelMsg::Show,
        Key::DELETE => LevelMsg::Delete,
        Key::ESCAPE => LevelMsg::Deselect,
        _ => return None,
    })
}

/// A level file while it is edited, for one [`LevelView`] after the other. The clones share it.
#[derive(Clone)]
pub struct LevelWork {
    state: Rc<RefCell<State>>,
    file: OpenFile,
}

impl LevelWork {
    /// Begins to edit `file`. `on_saved` is told the path after each save.
    pub(super) fn new(file: LevelFile, on_saved: impl Fn(&Path) + 'static) -> LevelWork {
        let mut state = State::new(&file);
        state.show();
        LevelWork {
            state: Rc::new(RefCell::new(state)),
            file: OpenFile::new(file.path, file.disk, on_saved),
        }
    }
}

/// The widgets of the level editor.
///
/// Make one with [`LevelView::new`], mount the layout it returns, call
/// [`sync`](LevelView::sync), then hand every [`LevelMsg`] to [`update`](LevelView::update).
pub struct LevelView<M: 'static> {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) handles: Handles<M>,
    pub(super) file: OpenFile,
    /// `State::revision` when the faces were last counted.
    counted: Cell<u64>,
    /// `State::fields` when the fields were last written.
    shown_fields: Cell<u64>,
}

impl<M: 'static> LevelView<M> {
    /// A view that goes on with `work`, and its layout with `corner` at the end of its first
    /// bar. `lift` turns the view's messages into the host's.
    pub(super) fn new(
        work: LevelWork,
        corner: Option<Layout<M>>,
        lift: impl Fn(LevelMsg) -> M + 'static,
    ) -> (LevelView<M>, Layout<M>) {
        let LevelWork { state, file } = work;
        let handles = Handles::default();
        let lift: layout::Lift<M> = Rc::new(lift);
        let layout = layout::build(&state, &handles, corner, &lift);
        let view = LevelView {
            state,
            handles,
            file,
            counted: Cell::new(0),
            shown_fields: Cell::new(0),
        };
        (view, layout)
    }

    /// The file being edited.
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// Whether the level differs from its file.
    pub fn has_unsaved_changes(&self) -> bool {
        self.state.borrow().editor.document.is_dirty()
    }

    /// The tool in use.
    pub fn tool(&self) -> Tool {
        self.state.borrow().editor.tool
    }

    /// The level as it is now.
    pub fn level(&self) -> Level {
        self.state.borrow().level().clone()
    }

    /// How full the list of faces is.
    pub fn budget(&self) -> Budget {
        self.state.borrow().budget
    }

    /// Where on the window a place of the level is drawn, for a host that drives the view with
    /// injected input. `None` before the layout has been painted, or if it is out of sight.
    pub fn spot_point(&self, ui: &Ui<M>, spot: [f64; 3]) -> Option<(i32, i32)> {
        let canvas = ui.window_bounds(self.handles.canvas.try_get()?.id());
        let state = self.state.borrow();
        let at = state.view().pixel(spot)?;
        let [x, y] = at.map(|part| (part * f64::from(state.screen.zoom())) as i32);
        let is_seen = (0..canvas.width()).contains(&x) && (0..canvas.height()).contains(&y);
        is_seen.then_some((canvas.left + x, canvas.top + y))
    }

    /// Where on the window the middle of a field is: the one with this number of those that
    /// send `msg`. `None` if it is not shown.
    pub fn field_point(&self, ui: &Ui<M>, msg: LevelMsg, number: usize) -> Option<(i32, i32)> {
        let field = self.handles.fields.find(msg, number);
        let field = field.or_else(|| self.handles.settings.find(msg, number));
        let bounds = ui.window_bounds(field?);
        let is_there = bounds.width() > 0 && bounds.height() > 0;
        let middle = (
            (bounds.left + bounds.right) / 2,
            (bounds.top + bounds.bottom) / 2,
        );
        is_there.then_some(middle)
    }

    /// Whether the keyboard writes into a field.
    pub fn is_typing(&self, ui: &Ui<M>) -> bool {
        let Some(holder) = ui.focus_holder() else {
            return false;
        };
        let (fields, settings) = (&self.handles.fields, &self.handles.settings);
        fields.hold(holder) || settings.hold(holder) || self.typed_number(ui).is_some()
    }

    /// Whether the widget that has the keyboard uses the key of a shortcut itself.
    pub(super) fn takes_key(&self, msg: LevelMsg, ui: &Ui<M>) -> bool {
        let is_in_stock = || {
            let holder = ui.focus_holder();
            holder.is_some() && self.handles.fields.stock_id() == holder
        };
        match msg {
            LevelMsg::Save | LevelMsg::Undo | LevelMsg::Redo => false,
            LevelMsg::Nudge(_) => self.is_typing(ui) || self.is_in_drop_down(ui) || is_in_stock(),
            LevelMsg::Deselect => self.is_typing(ui) || self.is_in_drop_down(ui),
            _ => self.is_typing(ui),
        }
    }

    /// Whether the arrow keys choose in a list that opens below its field.
    fn is_in_drop_down(&self, ui: &Ui<M>) -> bool {
        let holder = ui.focus_holder();
        let [presence, life] = self.handles.fields.drop_downs();
        [presence, life, &self.handles.snap].iter().any(|list| {
            let list = list.try_get();
            // An open list holds the keyboard for its field.
            list.is_some_and(|list| list.is_open() || holder == Some(list.id()))
        })
    }

    /// The field of numbers that has the keyboard.
    fn typed_number(&self, ui: &Ui<M>) -> Option<&Number<M>> {
        let holder = ui.focus_holder();
        let mut numbers = self.handles.fields.numbers();
        let field = numbers.find(|field| field.id() == holder);
        let mut settings = self.handles.settings.numbers();
        let field = field.or_else(|| settings.find(|field| field.id() == holder));
        field.filter(|_| holder.is_some())
    }

    /// A number typed into a field counts once the field loses the focus, which must happen
    /// before the fields show something else.
    pub(super) fn finish_typing(&self, ui: &Ui<M>) {
        let Some(number) = self.typed_number(ui) else {
            return;
        };
        self.focus_canvas(ui);
        if !number.is_new() {
            return;
        }
        let mut state = self.state.borrow_mut();
        match number.msg() {
            LevelMsg::Placed(msg) => self.placed_message(&mut state, msg),
            LevelMsg::Setting(msg) => self.setting_message(&mut state, msg),
            _ => {}
        }
    }

    pub(super) fn focus_canvas(&self, ui: &Ui<M>) {
        if let Some(canvas) = self.handles.canvas.try_get() {
            ui.focus(canvas.id());
        }
    }

    /// Acts on `msg` and brings the widgets up to date.
    pub fn update(&mut self, msg: LevelMsg, ui: &Ui<M>) {
        // These change what the fields show.
        if matches!(
            msg,
            LevelMsg::Save
                | LevelMsg::Tool(_)
                | LevelMsg::Stock(_)
                | LevelMsg::ShowLine(_)
                | LevelMsg::Canvas(Pointer::Down { .. })
        ) {
            self.finish_typing(ui);
        }
        self.act(msg);
        match msg {
            // The pointer stays with the widget a drag began on.
            LevelMsg::Canvas(pointer) => capture(ui, &self.handles.canvas, pointer),
            LevelMsg::ShowLine(line) => self.show_line(line, ui),
            LevelMsg::Reload => {
                self.take_up_changes(ui);
            }
            // Saving an unchanged level over another program's work is reading it.
            LevelMsg::Save if !self.take_up_changes(ui) => {
                // The failure is in the status bar.
                let _ = self.save();
            }
            // A click on a row leaves the keyboard with a list that is gone. What one chose
            // is moved with the arrow keys next, and not the choice.
            LevelMsg::Snap(_) | LevelMsg::Placed(PlacedMsg::Presence(_) | PlacedMsg::Life(_))
                if !self.is_in_drop_down(ui) =>
            {
                self.focus_canvas(ui);
            }
            _ => {}
        }
        self.sync(ui);
    }

    fn act(&self, msg: LevelMsg) {
        let state = &mut *self.state.borrow_mut();
        match msg {
            LevelMsg::Tool(tool) => state.set_tool(tool),
            LevelMsg::Undo | LevelMsg::Redo => state.step_back(msg == LevelMsg::Redo),
            LevelMsg::Fog(shown) => state.fog = shown,
            LevelMsg::Grid(shown) => state.grid = shown,
            LevelMsg::Frame(shown) => state.frame = shown,
            LevelMsg::Snap(index) => {
                state.editor.snap = SNAPS.get(index).copied().unwrap_or(state.editor.snap);
            }
            LevelMsg::Show => state.show(),
            LevelMsg::LookDown => state.look_down(),
            LevelMsg::Go(steps) => state.go(steps),
            LevelMsg::Nudge(steps) => state.nudge(steps),
            LevelMsg::Turn => state.turn(),
            LevelMsg::Delete => {
                state.let_go();
                state.editor.remove();
                state.touch();
            }
            LevelMsg::Deselect => {
                state.let_go();
                state.editor.select(None);
                state.set_tool(Tool::Choose);
            }
            LevelMsg::Stock(row) => state.choose_stock(row),
            LevelMsg::Placed(msg) => self.placed_message(state, msg),
            LevelMsg::Setting(msg) => self.setting_message(state, msg),
            LevelMsg::Reload => state.reload(),
            LevelMsg::Canvas(pointer) => state.pointer(pointer),
            // These need the file.
            LevelMsg::Save | LevelMsg::ShowLine(_) => {}
        }
        // These change only how it is shown.
        if matches!(
            msg,
            LevelMsg::Fog(_) | LevelMsg::Grid(_) | LevelMsg::Frame(_) | LevelMsg::Snap(_)
        ) {
            state.revision += 1;
        }
    }

    /// Brings every widget up to date with the editor. Call it once after the layout is
    /// mounted.
    pub fn sync(&mut self, ui: &Ui<M>) {
        let mut state = self.state.borrow_mut();
        if self.counted.replace(state.revision) != state.revision {
            state.count_faces();
        }
        let state = &*state;
        let handles = &self.handles;
        for (tool, button) in Tool::ALL.into_iter().zip(&handles.tools) {
            if let Some(button) = button.try_get() {
                ToggleButton::set_checked(&button, tool == state.editor.tool);
            }
        }
        if let Some(snap) = handles.snap.try_get() {
            let at = SNAPS.iter().position(|snap| *snap == state.editor.snap);
            snap.select(at.unwrap_or(0));
        }
        let light = state.editor.tool == Tool::Light;
        for (part, shown) in [
            (&handles.placed_part, !light),
            (&handles.settings_part, light),
        ] {
            if let Some(part) = part.try_get() {
                part.show(ui, shown);
            }
        }
        if self.shown_fields.replace(state.fields) != state.fields {
            self.show_fields(ui, state);
            self.show_settings(ui, state);
        }
        self.show_problem(state);
        if let Some(status) = handles.status.try_get() {
            write_status(&status, state);
        }
        if let Some(canvas) = handles.canvas.try_get() {
            canvas.invalidate();
        }
    }
}

/// What the status bar says.
fn write_status<M: 'static>(status: &StatusBar<M>, state: &State) {
    let level = state.level();
    let (pieces, things) = (level.pieces().count(), level.things().count());
    status.set_text(0, &format!("Meshes: {pieces}, things: {things}"));
    status.set_text(1, &state.budget.to_string());
    let [x, y, z] = state.eye.at.map(|part| format!("{part:.1}"));
    status.set_text(2, &format!("Camera at {x}, {y}, {z}"));
    let is_dirty = state.editor.document.is_dirty();
    let dirty = if is_dirty { "Unsaved changes" } else { "" };
    // "Saved" stops being true with the next change.
    let message = state.message.as_deref();
    let message = message.filter(|&message| message != "Saved" || !is_dirty);
    status.set_text(3, message.unwrap_or(dirty));
}
