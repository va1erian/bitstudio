//! [`MapView`]: the map editor as a piece of a window's layout.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use rivet_assets::{Map, Thing};
use xui_core::Px;
use xui_core::app::Ui;
use xui_core::arrange::{Handle, Layout};
use xui_core::backend::WidgetId;
use xui_core::geometry::Rect;
use xui_core::message::{Key, Modifiers};
use xui_core::widget::{HasText, NumberField, ToggleButton};

use super::fields::ThingMsg;
use super::file::MapFile;
use super::layout::{self, Handles};
use super::pane::Pane;
use super::state::{Guide, State};
use super::status::write_status;
use crate::map::{Camera, Tool};
use crate::project::OpenFile;
use crate::widgets::{Pointer, capture};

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
    /// Zoom the tile palette by this many steps.
    PaletteZoom(i32),
    /// Show the whole width of the tile palette.
    PaletteFit,
    /// Choose a tile set: 0 is none, then the project's pictures in order.
    TileSet(usize),
    /// Give the map the size in the two fields.
    Resize,
    /// Choose the side of a tile, by its place in `Map::BLOCKS`.
    Block(usize),
    /// Something of the things tool.
    Thing(ThingMsg),
    /// Read the pictures and the code again, after they changed on disk, and
    /// the map too if it has no unsaved changes.
    ReloadTiles,
    /// Choose the thing on this line of the map's file, counting from 1, and
    /// scroll to it.
    ShowLine(usize),
    /// The pointer did something on the map.
    Canvas(Pointer),
    /// The pointer did something on the tile palette.
    Palette(Pointer),
}

/// The keyboard shortcuts of the map editor: Ctrl+S, Ctrl+Z, Ctrl+Y or
/// Ctrl+Shift+Z, Ctrl+plus and Ctrl+minus, P, R, F, E, I, T and C for the tools,
/// the arrow keys to move the chosen thing or the camera, and Delete.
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
        Key::T => Tool::Things,
        Key::C => Tool::Camera,
        _ => return level_key(key).map(MapMsg::Thing),
    };
    Some(MapMsg::Tool(tool))
}

fn level_key(key: Key) -> Option<ThingMsg> {
    Some(match key {
        Key::LEFT => ThingMsg::Nudge(-1, 0),
        Key::RIGHT => ThingMsg::Nudge(1, 0),
        Key::UP => ThingMsg::Nudge(0, -1),
        Key::DOWN => ThingMsg::Nudge(0, 1),
        Key::DELETE => ThingMsg::Delete,
        _ => return None,
    })
}

/// A map file while it is edited, for one [`MapView`] after the other. The clones share it.
#[derive(Clone)]
pub struct MapWork {
    state: Rc<RefCell<State>>,
    file: OpenFile,
    pictures: Rc<Vec<String>>,
}

impl MapWork {
    /// Begins to edit `file`. `on_saved` is told the path after each save.
    pub(super) fn new(file: MapFile, on_saved: impl Fn(&Path) + 'static) -> MapWork {
        MapWork {
            state: Rc::new(RefCell::new(State::new(&file))),
            file: OpenFile::new(file.path, file.disk, on_saved),
            pictures: Rc::new(file.pictures),
        }
    }
}

/// The widgets of the map editor.
///
/// Make one with [`MapView::new`], mount the layout it returns, call
/// [`sync`](MapView::sync), then hand every [`MapMsg`] to
/// [`update`](MapView::update).
pub struct MapView<M: 'static> {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) handles: Handles<M>,
    pub(super) file: OpenFile,
    pictures: Rc<Vec<String>>,
    /// Whether the side panel has the width it opens at.
    panel_placed: bool,
    /// The map size last written into the size fields, so that typing in them
    /// is not undone by the next message.
    pub(super) sized: (u16, u16),
    /// The things whose kinds were last counted in the list.
    pub(super) shown_things: RefCell<Vec<Thing>>,
    /// `Level::fields` when the fields were last written.
    pub(super) shown_fields: Cell<u64>,
}

impl<M: 'static> MapView<M> {
    /// A view that goes on with `work`, and its layout with `corner` at the end of its first
    /// bar. `lift` turns the view's messages into the host's. `dpi` is the window's
    /// ([`Ui::dpi`]).
    pub(super) fn new(
        work: MapWork,
        dpi: u32,
        corner: Option<Layout<M>>,
        lift: impl Fn(MapMsg) -> M + 'static,
    ) -> (MapView<M>, Layout<M>) {
        let MapWork {
            state,
            file,
            pictures,
        } = work;
        state.borrow_mut().open_at(dpi);
        let handles = Handles::default();
        let layout = layout::build(&state, &handles, &pictures, corner, Rc::new(lift));
        let view = MapView {
            state,
            handles,
            file,
            pictures,
            panel_placed: false,
            sized: (0, 0),
            shown_things: RefCell::default(),
            shown_fields: Cell::new(0),
        };
        (view, layout)
    }

    /// The file being edited.
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// Whether the map differs from its file.
    pub fn has_unsaved_changes(&self) -> bool {
        self.state.borrow().editor.document.is_dirty()
    }

    /// The tool in use.
    pub fn tool(&self) -> Tool {
        self.state.borrow().editor.tool
    }

    /// Where on the window a widget of the tile panel is.
    pub(super) fn in_panel(&self, ui: &Ui<M>, id: WidgetId) -> Option<Rect> {
        let split = ui.bounds(self.handles.split.try_get()?.id());
        Some(moved(ui.bounds(id), split.left, split.top))
    }

    /// Where on the window the canvas is, which is all of the split's right
    /// pane.
    fn canvas_bounds(&self, ui: &Ui<M>) -> Option<Rect> {
        let split = ui.bounds(self.handles.split.try_get()?.id());
        let canvas = ui.bounds(self.handles.canvas.try_get()?.id());
        Some(moved(canvas, split.right - canvas.right, split.top))
    }

    /// Where on the window the middle of the map cell `x`, `y` is drawn, for
    /// a host that drives the view with injected input. `None` before the
    /// layout has been painted or when the cell is scrolled out of sight.
    pub fn cell_point(&self, ui: &Ui<M>, x: u16, y: u16) -> Option<(i32, i32)> {
        let bounds = self.canvas_bounds(ui)?;
        let state = self.state.borrow();
        let camera = state.map.camera;
        inside(&state.map, camera, (x, y)).map(|(x, y)| (bounds.left + x, bounds.top + y))
    }

    /// Where on the window the pixel `x`, `y` of the level is drawn. `None` as
    /// for [`cell_point`](MapView::cell_point).
    pub fn spot_point(&self, ui: &Ui<M>, x: i32, y: i32) -> Option<(i32, i32)> {
        let bounds = self.canvas_bounds(ui)?;
        let state = self.state.borrow();
        let (x, y) = state.map.camera.spot_position((x, y));
        let (width, height) = state.map.view();
        let shown = (0..width).contains(&x) && (0..height).contains(&y);
        shown.then_some((bounds.left + x, bounds.top + y))
    }

    /// Where on the window the middle of tile `x`, `y` of the palette is.
    pub fn palette_point(&self, ui: &Ui<M>, x: u16, y: u16) -> Option<(i32, i32)> {
        let bounds = self.in_panel(ui, self.handles.palette.try_get()?.id())?;
        let state = self.state.borrow();
        let camera = state.palette.camera;
        inside(&state.palette, camera, (x, y)).map(|(x, y)| (bounds.left + x, bounds.top + y))
    }

    /// Where on the window the middles of the width and height fields are.
    pub fn size_field_points(&self, ui: &Ui<M>) -> Option<((i32, i32), (i32, i32))> {
        let middle = |field: &Handle<NumberField<M>>| {
            let bounds = self.in_panel(ui, field.try_get()?.id())?;
            Some((
                (bounds.left + bounds.right) / 2,
                (bounds.top + bounds.bottom) / 2,
            ))
        };
        Some((middle(&self.handles.width)?, middle(&self.handles.height)?))
    }

    /// Once the canvas has a size, gives the side panel its part of it, and opens a map at a
    /// zoom that shows a whole screen.
    fn fit_screen(&mut self, ui: &Ui<M>) {
        if self.panel_placed {
            return;
        }
        ui.relayout();
        if let (Some(split), Some(canvas)) =
            (self.handles.split.try_get(), self.handles.canvas.try_get())
            && ui.bounds(canvas.id()).width() > 0
        {
            let width = Px(ui.bounds(split.id()).width()).to_dip(ui.dpi());
            split.set_position(layout::panel_width(width));
            ui.relayout();
            self.panel_placed = true;
        }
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

    /// Acts on `msg` and brings the widgets up to date.
    pub fn update(&mut self, msg: MapMsg, ui: &Ui<M>) {
        // A size typed into a field counts once the field loses the focus.
        if msg == MapMsg::Resize
            && let Some(canvas) = self.handles.canvas.try_get()
        {
            ui.focus(canvas.id());
        }
        // These change what the fields show.
        if matches!(
            msg,
            MapMsg::Save | MapMsg::ShowLine(_) | MapMsg::Canvas(Pointer::Down { .. })
        ) {
            self.finish_typing(ui);
        }
        let mut wants_save = false;
        let mut wants_file = false;
        {
            let mut state = self.state.borrow_mut();
            let state = &mut *state;
            match msg {
                MapMsg::Tool(tool) => state.set_tool(tool),
                MapMsg::Undo | MapMsg::Redo => state.step_back(msg == MapMsg::Redo),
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
                        .and_then(|path| Map::tiles_path(path));
                    state.finish_drag();
                    state.editor.document.set_tiles(chosen);
                    state.follow_document();
                    state.chosen = None;
                }
                MapMsg::Resize => {
                    // Beyond the limits the map stops at them.
                    let side = |field: &Handle<NumberField<M>>| field.get().value().round() as u16;
                    let (width, height) = (side(&self.handles.width), side(&self.handles.height));
                    state.finish_drag();
                    state.editor.document.resize(width, height);
                    state.follow_document();
                }
                MapMsg::Block(index) => {
                    if let Some(&side) = Map::BLOCKS.get(index) {
                        state.finish_drag();
                        state.editor.document.change(|map| map.block = side);
                        state.follow_document();
                        state.chosen = None;
                    }
                }
                MapMsg::Thing(msg) => self.thing_message(state, msg),
                MapMsg::PaletteZoom(steps) => state.zoom_palette(steps),
                MapMsg::PaletteFit => state.fit_palette(),
                MapMsg::ReloadTiles => {
                    state.reload_tiles();
                    let State { level, root, .. } = state;
                    level.reload(root);
                    wants_file = true;
                }
                MapMsg::Canvas(pointer) => state.canvas_pointer(pointer),
                MapMsg::Palette(pointer) => state.palette_pointer(pointer),
                // Below, as the file is read for it.
                MapMsg::ShowLine(_) => {}
            }
        }
        // The pointer stays with the widget a drag began on.
        match msg {
            MapMsg::Canvas(pointer) => capture(ui, &self.handles.canvas, pointer),
            MapMsg::Palette(pointer) => capture(ui, &self.handles.palette, pointer),
            _ => {}
        }
        if let MapMsg::ShowLine(line) = msg {
            self.show_line(line, ui);
        }
        if wants_file {
            self.take_up_changes(ui);
        }
        // Saving an unchanged map over another program's work is reading it.
        if wants_save && !self.take_up_changes(ui) {
            // The failure is in the status bar.
            let _ = self.save();
        }
        self.sync(ui);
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
        if let Some(combo) = handles.block.try_get() {
            combo.select(
                Map::BLOCKS
                    .iter()
                    .position(|&s| s == map.block)
                    .unwrap_or(0),
            );
        }
        let things = state.editor.tool.is_for_level();
        for (part, shown) in [(&handles.tile_part, !things), (&handles.thing_part, things)] {
            if let Some(part) = part.try_get() {
                part.show(ui, shown);
            }
        }
        self.sync_things(ui, &state);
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

/// `rect` moved right by `x` and down by `y`.
fn moved(rect: Rect, x: i32, y: i32) -> Rect {
    Rect::new(rect.left + x, rect.top + y, rect.right + x, rect.bottom + y)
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
