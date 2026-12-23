//! [`MapView`]: the map editor as a piece of a window's layout.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{Handle, Layout};
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{ComboBox, HasText, NumberField, StatusBar, ToggleButton};

use super::file::{MapFile, save};
use super::layout::{self, Handles};
use super::pane::{Pane, Pointer};
use super::state::{Guide, State};
use super::surface::Surface;
use crate::EditorError;
use crate::map::{Camera, Tool};

/// What the map editor's widgets ask of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapMsg {
    /// Choose a tool.
    Tool(Tool),
    /// Take the last change back.
    Undo,
    /// Do it again.
    Redo,
    /// Write the file.
    Save,
    /// Show or hide the cell grid.
    Grid(bool),
    /// Choose a screen outline, by its place in [`Guide::ALL`].
    Guide(usize),
    /// Zoom the map by this many steps.
    Zoom(i32),
    /// Choose a tile set: 0 is none, then the project's pictures in order.
    TileSet(usize),
    /// Give the map the size in the two fields.
    Resize,
    /// Read the tile set again, after its picture changed on disk.
    ReloadTiles,
    /// The pointer did something on the map.
    Canvas(Pointer),
    /// The pointer did something on the tile palette.
    Palette(Pointer),
}

/// The keyboard shortcuts of the map editor: Ctrl+S, Ctrl+Z, Ctrl+Y or
/// Ctrl+Shift+Z, Ctrl+plus and Ctrl+minus, and P, R, F, E and I for the tools.
///
/// [`open_map`](super::open_map) wires them itself. A host that embeds a
/// [`MapView`] calls this from its own key hook while the map has the keyboard.
pub fn map_shortcut(key: Key, modifiers: Modifiers) -> Option<MapMsg> {
    // Windows virtual-key codes xui has no names for: `VK_OEM_PLUS`,
    // `VK_OEM_MINUS`, `VK_ADD` and `VK_SUBTRACT`.
    const PLUS: Key = Key::from_code(0xBB);
    const MINUS: Key = Key::from_code(0xBD);
    const NUMPAD_PLUS: Key = Key::from_code(0x6B);
    const NUMPAD_MINUS: Key = Key::from_code(0x6D);
    if modifiers.alt || modifiers.win {
        return None;
    }
    if modifiers.ctrl {
        return match key {
            Key::S => Some(MapMsg::Save),
            Key::Z if modifiers.shift => Some(MapMsg::Redo),
            Key::Z => Some(MapMsg::Undo),
            Key::Y => Some(MapMsg::Redo),
            PLUS | NUMPAD_PLUS => Some(MapMsg::Zoom(1)),
            MINUS | NUMPAD_MINUS => Some(MapMsg::Zoom(-1)),
            _ => None,
        };
    }
    let tool = match key {
        Key::P => Tool::Pencil,
        Key::R => Tool::Rectangle,
        Key::F => Tool::Fill,
        Key::E => Tool::Eraser,
        Key::I => Tool::Picker,
        _ => return None,
    };
    Some(MapMsg::Tool(tool))
}

/// The hook told about each save.
pub(super) type OnSaved = Rc<dyn Fn(&Path)>;

/// The map editor inside a host's window.
///
/// Make one with [`MapView::new`], mount the layout it returns, call
/// [`sync`](MapView::sync), then hand every [`MapMsg`] to
/// [`update`](MapView::update).
pub struct MapView<M: 'static> {
    pub(super) state: Rc<RefCell<State>>,
    handles: Handles<M>,
    path: PathBuf,
    pictures: Vec<String>,
    on_saved: OnSaved,
    /// The map size last written into the size fields, so that typing in them
    /// is not undone by the next message.
    sized: (u16, u16),
}

impl<M: 'static> MapView<M> {
    /// A view of `file`, and its layout. `lift` turns the view's messages into
    /// the host's; `on_saved` is told the path after each save. `dpi` is the
    /// window's ([`Ui::dpi`]).
    pub fn new(
        file: MapFile,
        dpi: u32,
        on_saved: impl Fn(&Path) + 'static,
        lift: impl Fn(MapMsg) -> M + 'static,
    ) -> (MapView<M>, Layout<M>) {
        let state = Rc::new(RefCell::new(State::new(&file, dpi)));
        let handles = Handles::default();
        let layout = layout::build(&state, &handles, &file.pictures, Rc::new(lift));
        let view = MapView {
            state,
            handles,
            path: file.path,
            pictures: file.pictures,
            on_saved: Rc::new(on_saved),
            sized: (0, 0),
        };
        (view, layout)
    }

    /// The file being edited.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the map differs from its file.
    pub fn has_unsaved_changes(&self) -> bool {
        self.state.borrow().editor.document.is_dirty()
    }

    /// The tool in use.
    pub fn tool(&self) -> Tool {
        self.state.borrow().editor.tool
    }

    /// Where on the window the middle of the map cell `x`, `y` is drawn, for
    /// a host that drives the view with injected input. `None` before the
    /// layout has been painted or when the cell is scrolled out of sight.
    pub fn cell_point(&self, ui: &Ui<M>, x: u16, y: u16) -> Option<(i32, i32)> {
        let bounds = ui.bounds(self.handles.canvas.try_get()?.id());
        let state = self.state.borrow();
        let camera = state.map.camera;
        inside(&state.map, camera, (x, y)).map(|(x, y)| (bounds.left + x, bounds.top + y))
    }

    /// Where on the window the middle of tile `x`, `y` of the palette is.
    pub fn palette_point(&self, ui: &Ui<M>, x: u16, y: u16) -> Option<(i32, i32)> {
        let bounds = ui.bounds(self.handles.palette.try_get()?.id());
        let state = self.state.borrow();
        let camera = state.palette.camera;
        inside(&state.palette, camera, (x, y)).map(|(x, y)| (bounds.left + x, bounds.top + y))
    }

    /// Where on the window the middles of the width and height fields are.
    pub fn size_field_points(&self, ui: &Ui<M>) -> Option<((i32, i32), (i32, i32))> {
        let middle = |field: &Handle<NumberField<M>>| {
            let bounds = ui.bounds(field.try_get()?.id());
            Some((
                (bounds.left + bounds.right) / 2,
                (bounds.top + bounds.bottom) / 2,
            ))
        };
        Some((middle(&self.handles.width)?, middle(&self.handles.height)?))
    }

    /// Once the canvas has a size, opens at a zoom that shows a whole screen.
    fn fit_screen(&mut self, ui: &Ui<M>) {
        if self.state.borrow().map_fitted {
            return;
        }
        ui.relayout();
        if let Some(canvas) = self.handles.canvas.try_get() {
            let bounds = ui.bounds(canvas.id());
            if bounds.width() > 0 && bounds.height() > 0 {
                let mut state = self.state.borrow_mut();
                state
                    .map
                    .resize((bounds.width(), bounds.height()), ui.dpi());
                state.fit_screen((bounds.width(), bounds.height()));
            }
        }
    }

    /// Writes the file and tells the save hook. The failure is also shown in
    /// the status bar.
    pub fn save(&mut self) -> Result<(), EditorError> {
        let result = {
            let mut state = self.state.borrow_mut();
            state.finish_drag();
            state.editor.document.end_stroke();
            let result = save(&self.path, state.editor.document.map());
            match &result {
                Ok(()) => {
                    state.editor.document.mark_saved();
                    state.message = Some("Saved".to_string());
                }
                Err(error) => state.message = Some(format!("Save failed: {error}")),
            }
            result
        };
        if result.is_ok() {
            (self.on_saved)(&self.path);
        }
        result
    }

    /// Acts on `msg` and brings the widgets up to date.
    pub fn update(&mut self, msg: MapMsg, ui: &Ui<M>) {
        if !matches!(msg, MapMsg::TileSet(_) | MapMsg::Guide(_)) {
            self.adopt_choices(ui);
        }
        // A size typed into a field counts once the field loses the focus.
        if msg == MapMsg::Resize
            && let Some(canvas) = self.handles.canvas.try_get()
        {
            ui.focus(canvas.id());
        }
        let mut wants_save = false;
        {
            let mut state = self.state.borrow_mut();
            let state = &mut *state;
            let tiles_before = state.editor.document.map().tiles.clone();
            match msg {
                MapMsg::Tool(tool) => state.set_tool(tool),
                MapMsg::Undo | MapMsg::Redo => {
                    state.finish_drag();
                    if msg == MapMsg::Undo {
                        state.editor.document.undo();
                    } else {
                        state.editor.document.redo();
                    }
                    state.follow_document(tiles_before);
                }
                MapMsg::Save => wants_save = true,
                MapMsg::Grid(grid) => {
                    state.grid = grid;
                    state.revision += 1;
                }
                MapMsg::Guide(index) => {
                    state.guide = Guide::ALL.get(index).copied().unwrap_or_default();
                    state.revision += 1;
                }
                MapMsg::Zoom(steps) => {
                    state.map.zoom_by(steps);
                    state.revision += 1;
                }
                MapMsg::TileSet(index) => {
                    let chosen = index
                        .checked_sub(1)
                        .and_then(|i| self.pictures.get(i))
                        .and_then(|path| rivet_assets::Map::tiles_path(path));
                    state.finish_drag();
                    state.editor.document.set_tiles(chosen);
                    state.follow_document(tiles_before);
                    state.chosen = None;
                }
                MapMsg::Resize => {
                    let side = |field: &Handle<NumberField<M>>| {
                        field.get().value().clamp(1.0, 256.0).round() as u16
                    };
                    let (width, height) = (side(&self.handles.width), side(&self.handles.height));
                    state.finish_drag();
                    state.editor.document.resize(width, height);
                    state.follow_document(tiles_before);
                }
                MapMsg::ReloadTiles => state.reload_tiles(),
                MapMsg::Canvas(pointer) => state.canvas_pointer(pointer),
                MapMsg::Palette(pointer) => state.palette_pointer(pointer),
            }
        }
        // The pointer stays with the widget a drag began on.
        match msg {
            MapMsg::Canvas(pointer) => capture(ui, &self.handles.canvas, pointer),
            MapMsg::Palette(pointer) => capture(ui, &self.handles.palette, pointer),
            _ => {}
        }
        if wants_save {
            // The failure is in the status bar.
            let _ = self.save();
        }
        self.sync(ui);
    }

    /// Takes up what was chosen in a combo box with the arrow keys, which xui
    /// does not report.
    fn adopt_choices(&mut self, ui: &Ui<M>) {
        let shown = |combo: &Handle<ComboBox<M>>| combo.try_get().map(|c| c.selected());
        let guide = Guide::ALL
            .iter()
            .position(|g| *g == self.state.borrow().guide);
        let guide = shown(&self.handles.guide).filter(|at| Some(*at) != guide);
        let tiles = shown(&self.handles.tile_set).filter(|at| *at != self.tile_set_row());
        let guide = guide.map(MapMsg::Guide);
        for choice in guide.into_iter().chain(tiles.map(MapMsg::TileSet)) {
            self.update(choice, ui);
        }
    }

    /// The row of the map's tile set in its combo box; the first is "none".
    fn tile_set_row(&self) -> usize {
        let state = self.state.borrow();
        let named = state.editor.document.map().tiles.as_ref();
        let at = named.and_then(|name| self.pictures.iter().position(|p| p == name));
        at.map_or(0, |i| i + 1)
    }

    /// Brings every widget up to date with the editor. Call it once after the
    /// layout is mounted.
    pub fn sync(&mut self, ui: &Ui<M>) {
        self.fit_screen(ui);
        let state = self.state.borrow();
        let map = state.editor.document.map();
        let handles = &self.handles;
        for (tool, button) in Tool::ALL.into_iter().zip(&handles.tools) {
            if let Some(button) = button.try_get() {
                ToggleButton::set_checked(&button, tool == state.editor.tool);
            }
        }
        if self.sized != (map.width, map.height) {
            self.sized = (map.width, map.height);
            for (field, value) in [(&handles.width, map.width), (&handles.height, map.height)] {
                if let Some(field) = field.try_get() {
                    field.set_value(f64::from(value));
                }
            }
        }
        if let Some(combo) = handles.tile_set.try_get() {
            combo.select(self.tile_set_row());
        }
        if let Some(label) = handles.zoom.try_get() {
            label.set_text(&format!("{}x", state.map.camera.zoom()));
        }
        if let Some(status) = handles.status.try_get() {
            write_status(&status, &state);
        }
        for surface in [&handles.canvas, &handles.palette] {
            if let Some(surface) = surface.try_get() {
                surface.invalidate();
            }
        }
    }
}

/// The middle of `cell` in the pane's pixels, if it has one that shows.
fn inside(pane: &Pane, camera: Camera, (x, y): (u16, u16)) -> Option<(i32, i32)> {
    if u32::from(x) >= pane.cells.0 || u32::from(y) >= pane.cells.1 {
        return None;
    }
    let (left, top) = camera.position((i32::from(x), i32::from(y)));
    let half = camera.cell_size() / 2;
    let (x, y) = (left + half, top + half);
    let (width, height) = pane.view();
    ((0..width).contains(&x) && (0..height).contains(&y)).then_some((x, y))
}

fn capture<M: 'static>(ui: &Ui<M>, surface: &Handle<Surface<M>>, pointer: Pointer) {
    match pointer {
        Pointer::Down { .. } => {
            if let Some(surface) = surface.try_get() {
                ui.focus(surface.id());
                ui.set_capture(surface.id());
            }
        }
        Pointer::Up => ui.release_capture(),
        _ => {}
    }
}

fn write_status<M: 'static>(status: &StatusBar<M>, state: &State) {
    let document = &state.editor.document;
    let map = document.map();
    let at = state
        .hover
        .and_then(|cell| document.get(cell).map(|tile| (cell, tile)));
    let cell = at.map_or_else(String::new, |((x, y), tile)| {
        if tile == rivet_assets::Map::EMPTY {
            format!("Cell {x}, {y}: empty")
        } else {
            format!("Cell {x}, {y}: tile {tile}")
        }
    });
    let stamp = &state.editor.stamp;
    let brush = if (stamp.width(), stamp.height()) == (1, 1) {
        match stamp.tile(0, 0) {
            rivet_assets::Map::EMPTY => "Stamp: empty".to_string(),
            tile => format!("Stamp: tile {tile}"),
        }
    } else {
        format!("Stamp: {} x {} tiles", stamp.width(), stamp.height())
    };
    status.set_text(0, &cell);
    status.set_text(1, &format!("Map {} x {}", map.width, map.height));
    status.set_text(2, &brush);
    let dirty = if document.is_dirty() {
        "Unsaved changes"
    } else {
        ""
    };
    // "Saved" stops being true with the next change.
    let message = state
        .message
        .as_deref()
        .filter(|&message| message != "Saved" || !document.is_dirty());
    status.set_text(3, message.unwrap_or(dirty));
}
