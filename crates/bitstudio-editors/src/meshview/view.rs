//! [`MeshView`]: the mesh editor, between its model and its widgets.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use rivet_space::Mesh;
use xui_core::app::Ui;
use xui_core::arrange::Layout;
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{StatusBar, ToggleButton};

use super::file::MeshFile;
use super::layout::{self, Handles, Lift};
use super::panel::PanelMsg;
use super::state::State;
use super::window::MeshWindowMsg;
use crate::mesh::{Chosen, Kind, SNAPS, Solid};
use crate::project::OpenFile;
use crate::widgets::{Pointer, capture};

/// What the mesh editor's widgets ask of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshMsg {
    /// Let a click choose this.
    Kind(Kind),
    /// Add a body.
    Add(Solid),
    /// Take the last change back.
    Undo,
    /// Do it again.
    Redo,
    /// Write the file.
    Save,
    /// Pull what is chosen out.
    Extrude,
    /// Cut through it.
    Cut,
    /// Make one point of it.
    Join,
    /// Make a face between the points.
    Fill,
    /// Add the other half.
    Mirror,
    /// Let faces look the other way.
    Flip,
    /// Take it away.
    Delete,
    /// Choose all there is.
    All,
    /// Choose nothing.
    Deselect,
    /// Move what is chosen by so many steps to the right, up and away.
    Nudge([i32; 3]),
    /// Show the floor.
    Floor(bool),
    /// See what is behind the faces, too.
    Through(bool),
    /// Choose where points snap to, by its place in [`SNAPS`].
    Snap(usize),
    /// Look at what is chosen, or at all of the mesh.
    Show,
    /// Look along the nearest axis.
    Straight,
    /// Something of the panel.
    Panel(PanelMsg),
    /// Read the project's pictures again, and the mesh too if it has no unsaved changes.
    Reload,
    /// Choose the face on this line of the file, counting from 1, and look at it.
    ShowLine(usize),
    /// The pointer did something on the mesh.
    Canvas(Pointer),
}

/// The keyboard shortcuts of the mesh editor: Ctrl+S, Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z, Ctrl+A;
/// 1, 2 and 3 for points, edges and faces; E, C, J, N, M and T for what the buttons do; the
/// arrow keys, page up and page down to move what is chosen, F and V to look at it, Delete and
/// Escape.
pub fn mesh_shortcut(key: Key, modifiers: Modifiers) -> Option<MeshMsg> {
    if modifiers.alt || modifiers.win {
        return None;
    }
    if modifiers.ctrl {
        return match key {
            Key::S => Some(MeshMsg::Save),
            Key::Z if modifiers.shift => Some(MeshMsg::Redo),
            Key::Z => Some(MeshMsg::Undo),
            Key::Y => Some(MeshMsg::Redo),
            Key::A => Some(MeshMsg::All),
            _ => None,
        };
    }
    Some(match key {
        Key::DIGIT1 => MeshMsg::Kind(Kind::Points),
        Key::DIGIT2 => MeshMsg::Kind(Kind::Edges),
        Key::DIGIT3 => MeshMsg::Kind(Kind::Faces),
        Key::E => MeshMsg::Extrude,
        Key::C => MeshMsg::Cut,
        Key::J => MeshMsg::Join,
        Key::N => MeshMsg::Fill,
        Key::M => MeshMsg::Mirror,
        Key::T => MeshMsg::Flip,
        Key::F => MeshMsg::Show,
        Key::V => MeshMsg::Straight,
        Key::LEFT => MeshMsg::Nudge([-1, 0, 0]),
        Key::RIGHT => MeshMsg::Nudge([1, 0, 0]),
        Key::UP => MeshMsg::Nudge([0, 1, 0]),
        Key::DOWN => MeshMsg::Nudge([0, -1, 0]),
        Key::PAGE_UP => MeshMsg::Nudge([0, 0, 1]),
        Key::PAGE_DOWN => MeshMsg::Nudge([0, 0, -1]),
        Key::DELETE => MeshMsg::Delete,
        Key::ESCAPE => MeshMsg::Deselect,
        _ => return None,
    })
}

/// A mesh file while it is edited, for one [`MeshView`] after the other. The clones share it.
#[derive(Clone)]
pub struct MeshWork {
    state: Rc<RefCell<State>>,
    file: OpenFile,
}

impl MeshWork {
    /// Begins to edit `file`. `on_saved` is told the path after each save.
    pub(super) fn new(file: MeshFile, on_saved: impl Fn(&Path) + 'static) -> MeshWork {
        MeshWork {
            state: Rc::new(RefCell::new(State::new(&file))),
            file: OpenFile::new(file.path, file.disk, on_saved),
        }
    }
}

/// The widgets of the mesh editor.
pub struct MeshView {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) handles: Handles,
    pub(super) file: OpenFile,
    /// `State::fields` when the fields were last written.
    shown_fields: Cell<u64>,
}

impl MeshView {
    /// A view that goes on with `work`, and its layout with `corner` at the end of its first
    /// bar.
    pub(super) fn new(
        work: MeshWork,
        corner: Option<Layout<MeshWindowMsg>>,
    ) -> (MeshView, Layout<MeshWindowMsg>) {
        let MeshWork { state, file } = work;
        let handles = Handles::default();
        let lift: Lift = Rc::new(MeshWindowMsg::View);
        let layout = layout::build(&state, &handles, corner, &lift);
        let view = MeshView {
            state,
            handles,
            file,
            shown_fields: Cell::new(0),
        };
        (view, layout)
    }

    /// The mesh as it is now.
    pub fn mesh(&self) -> Mesh {
        self.state.borrow().editor.mesh().clone()
    }

    /// What is chosen of it.
    pub fn chosen(&self) -> Chosen {
        self.state.borrow().editor.chosen().clone()
    }

    /// What the status bar says about the mesh.
    pub fn problem(&self) -> String {
        self.state.borrow().problem()
    }

    /// What it says about the last thing one did.
    pub fn message(&self) -> Option<String> {
        self.state.borrow().message.clone()
    }

    /// Where on the window a place of the mesh is drawn, for a host that drives the view with
    /// injected input. `None` before the layout has been painted, or if it is out of sight.
    pub fn spot_point(&self, ui: &Ui<MeshWindowMsg>, spot: [f64; 3]) -> Option<(i32, i32)> {
        let canvas = ui.window_bounds(self.handles.canvas.try_get()?.id());
        let state = self.state.borrow();
        let at = state.view().pixel(spot)?;
        let [x, y] = at.map(|part| (part * f64::from(state.screen.zoom())) as i32);
        let is_seen = (0..canvas.width()).contains(&x) && (0..canvas.height()).contains(&y);
        is_seen.then_some((canvas.left + x, canvas.top + y))
    }

    /// Where on the window a pixel of the texture under the chosen faces is.
    pub fn sheet_point(&self, ui: &Ui<MeshWindowMsg>, pixel: [f64; 2]) -> Option<(i32, i32)> {
        let sheet = ui.window_bounds(self.handles.fields.sheet.try_get()?.id());
        let state = self.state.borrow();
        state.sheet.as_ref()?;
        let [x, y] = state.laid.pixel(pixel);
        Some((sheet.left + x, sheet.top + y))
    }

    /// Where on the window the middle of a field is: the one with this number of those that
    /// send `msg`. `None` if it is not shown.
    pub fn field_point(
        &self,
        ui: &Ui<MeshWindowMsg>,
        msg: MeshMsg,
        number: usize,
    ) -> Option<(i32, i32)> {
        let bounds = ui.window_bounds(self.handles.fields.find(msg, number)?);
        let middle = (
            (bounds.left + bounds.right) / 2,
            (bounds.top + bounds.bottom) / 2,
        );
        (bounds.width() > 0 && bounds.height() > 0).then_some(middle)
    }

    /// Whether the keyboard writes into a field.
    pub(super) fn is_typing(&self, ui: &Ui<MeshWindowMsg>) -> bool {
        let Some(holder) = ui.focus_holder() else {
            return false;
        };
        let fields = &self.handles.fields;
        let mut numbers = fields.numbers();
        fields.paint_id() == Some(holder) || numbers.any(|field| field.id() == Some(holder))
    }

    /// Whether the widget that has the keyboard uses the key of a shortcut itself.
    pub(super) fn uses_key(&self, msg: MeshMsg, ui: &Ui<MeshWindowMsg>) -> bool {
        match msg {
            MeshMsg::Save | MeshMsg::Undo | MeshMsg::Redo => false,
            MeshMsg::Nudge(_) => {
                let holder = ui.focus_holder();
                let is_in_list = holder.is_some() && self.handles.fields.textures_id() == holder;
                self.is_typing(ui) || self.is_in_drop_down(ui) || is_in_list
            }
            MeshMsg::Deselect => self.is_typing(ui) || self.is_in_drop_down(ui),
            _ => self.is_typing(ui),
        }
    }

    /// Whether the arrow keys choose in a list that opens below its field.
    fn is_in_drop_down(&self, ui: &Ui<MeshWindowMsg>) -> bool {
        let holder = ui.focus_holder();
        let lists = [self.handles.fields.drop_down(), &self.handles.snap];
        lists.iter().any(|list| {
            let list = list.try_get();
            // An open list holds the keyboard for its field.
            list.is_some_and(|list| list.is_open() || holder == Some(list.id()))
        })
    }

    /// A number typed into a field counts once the field loses the focus, which must happen
    /// before the fields show something else.
    pub(super) fn take_typed(&self, ui: &Ui<MeshWindowMsg>) {
        let holder = ui.focus_holder();
        let mut numbers = self.handles.fields.numbers();
        let field = numbers.find(|field| holder.is_some() && field.id() == holder);
        let Some(number) = field else { return };
        self.focus_canvas(ui);
        if let (true, MeshMsg::Panel(msg)) = (number.is_new(), number.msg()) {
            self.panel_message(&mut self.state.borrow_mut(), msg);
        }
    }

    pub(super) fn focus_canvas(&self, ui: &Ui<MeshWindowMsg>) {
        if let Some(canvas) = self.handles.canvas.try_get() {
            ui.focus(canvas.id());
        }
    }

    pub(super) fn act_on(&mut self, msg: MeshMsg, ui: &Ui<MeshWindowMsg>) {
        // Moving the pointer and the like leaves the fields as they are.
        let is_quiet = |pointer: Pointer| !matches!(pointer, Pointer::Down { .. });
        match msg {
            MeshMsg::Canvas(pointer)
            | MeshMsg::Panel(PanelMsg::Sheet(pointer) | PanelMsg::Swatches(pointer))
                if is_quiet(pointer) => {}
            MeshMsg::Panel(PanelMsg::Middle | PanelMsg::Long | PanelMsg::Smooth) => {}
            _ => self.take_typed(ui),
        }
        self.act(msg);
        match msg {
            // The pointer stays with the widget a drag began on.
            MeshMsg::Canvas(pointer) => capture(ui, &self.handles.canvas, pointer),
            MeshMsg::Panel(PanelMsg::Sheet(pointer)) => {
                capture(ui, &self.handles.fields.sheet, pointer);
            }
            MeshMsg::ShowLine(line) => self.go_to_line(line, ui),
            MeshMsg::Reload => {
                self.take_up_changes(ui);
            }
            // Saving an unchanged mesh over another program's work is reading it.
            MeshMsg::Save if !self.take_up_changes(ui) => {
                // The failure is in the status bar.
                let _ = self.save_checked();
            }
            // A click on a row leaves the keyboard with a list that is gone.
            MeshMsg::Snap(_) | MeshMsg::Panel(PanelMsg::Mix(_)) if !self.is_in_drop_down(ui) => {
                self.focus_canvas(ui);
            }
            _ => {}
        }
    }

    fn act(&self, msg: MeshMsg) {
        let state = &mut *self.state.borrow_mut();
        match msg {
            MeshMsg::Kind(kind) => {
                state.let_go();
                state.editor.set_kind(kind);
            }
            MeshMsg::Add(solid) => {
                state.does(|editor| editor.add(solid));
                if state.editor.chosen().len() == state.editor.mesh().faces.len() {
                    // The first one of an empty file.
                    state.show();
                }
            }
            MeshMsg::Undo | MeshMsg::Redo => {
                state.let_go();
                state.editor.back(msg == MeshMsg::Redo);
            }
            MeshMsg::Extrude => state.does(|editor| editor.extrude()),
            MeshMsg::Cut => state.does(|editor| editor.cut()),
            MeshMsg::Join => state.does(|editor| editor.join()),
            MeshMsg::Fill => {
                let eye = state.orbit.eye();
                state.does(|editor| editor.fill(&eye));
            }
            MeshMsg::Mirror => state.does(|editor| editor.mirror()),
            MeshMsg::Flip => state.does(|editor| editor.flip()),
            MeshMsg::Delete => {
                state.let_go();
                state.editor.remove();
            }
            MeshMsg::All | MeshMsg::Deselect => {
                state.let_go();
                let kind = state.editor.chosen().kind();
                let there = match msg {
                    MeshMsg::All => Chosen::all(kind, state.editor.mesh()),
                    _ => Chosen::none(kind),
                };
                state.editor.choose_all(there, false);
            }
            MeshMsg::Nudge(steps) => return state.nudge(steps),
            MeshMsg::Floor(shown) => return state.show_floor(shown),
            MeshMsg::Through(through) => state.through = through,
            MeshMsg::Snap(at) => {
                state.editor.snap = SNAPS.get(at).copied().unwrap_or(state.editor.snap);
            }
            MeshMsg::Show => return state.show(),
            MeshMsg::Straight => return state.orbit.straighten(),
            MeshMsg::Panel(msg) => return self.panel_message(state, msg),
            MeshMsg::Reload => return state.reload(),
            MeshMsg::Canvas(pointer) => return state.pointer(pointer),
            // These need the file.
            MeshMsg::Save | MeshMsg::ShowLine(_) => return,
        }
        state.touch();
    }

    /// Brings every widget up to date with the editor.
    pub(super) fn show_all(&self, ui: &Ui<MeshWindowMsg>) {
        let state = &*self.state.borrow();
        let handles = &self.handles;
        for (kind, button) in Kind::ALL.into_iter().zip(&handles.kinds) {
            if let Some(button) = button.try_get() {
                ToggleButton::set_checked(&button, kind == state.editor.chosen().kind());
            }
        }
        if let Some(snap) = handles.snap.try_get() {
            let at = SNAPS.iter().position(|snap| *snap == state.editor.snap);
            snap.select(at.unwrap_or(0));
        }
        if self.shown_fields.replace(state.fields) != state.fields {
            self.show_fields(ui, state);
        }
        if let Some(status) = handles.status.try_get() {
            write_status(&status, state);
        }
        for canvas in [&handles.canvas, &handles.fields.sheet] {
            if let Some(canvas) = canvas.try_get() {
                canvas.invalidate();
            }
        }
    }
}

/// What the status bar says.
fn write_status(status: &StatusBar<MeshWindowMsg>, state: &State) {
    let mesh = state.editor.mesh();
    let (points, faces) = (mesh.points.len(), mesh.faces.len());
    status.set_text(0, &format!("Points: {points}, faces: {faces}"));
    let chosen = state.editor.chosen();
    let name = chosen.kind().label().to_lowercase();
    status.set_text(1, &format!("Chosen {name}: {}", chosen.len()));
    status.set_text(2, &state.problem());
    let is_dirty = state.editor.document.is_dirty();
    let dirty = if is_dirty { "Unsaved changes" } else { "" };
    // "Saved" stops being true with the next change.
    let message = state.message.as_deref();
    let message = message.filter(|&message| message != "Saved" || !is_dirty);
    status.set_text(3, message.unwrap_or(dirty));
}
