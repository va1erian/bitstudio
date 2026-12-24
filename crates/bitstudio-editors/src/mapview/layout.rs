//! The map view's widgets: a tool bar, the tile panel, the canvas and a status
//! bar.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, build as custom, button, checkbox, column, combo_box, label,
    number_field, row, separator, spacer, split, status_bar, toggle_button, vertical_separator,
};
use xui_core::backend::Painter;
use xui_core::widget::{ComboBox, Label, Lucide, NumberField, Split, StatusBar, ToggleButton};
use xui_core::{Dip, Insets};

use super::paint::{map_painter, palette_painter};
use super::pane::Pointer;
use super::state::{Guide, State};
use super::surface::Surface;
use super::view::MapMsg;
use crate::map::Tool;

/// The width the tile panel's fields need.
const PANEL: Dip = Dip(248.0);

/// The width the tile panel opens at in a view `width` wide: a fifth of it, so
/// that the tiles are not lost on a large screen.
pub(super) fn panel_width(width: Dip) -> Dip {
    Dip((width.0 / 5.0).clamp(PANEL.0, 800.0))
}

/// The widgets the view changes after mounting.
pub(super) struct Handles<M: 'static> {
    pub tools: [Handle<ToggleButton<M>>; 5],
    pub split: Handle<Split<M>>,
    pub canvas: Handle<Surface<M>>,
    pub palette: Handle<Surface<M>>,
    pub tile_set: Handle<ComboBox<M>>,
    pub width: Handle<NumberField<M>>,
    pub height: Handle<NumberField<M>>,
    pub zoom: Handle<Label<M>>,
    pub status: Handle<StatusBar<M>>,
}

impl<M: 'static> Default for Handles<M> {
    fn default() -> Handles<M> {
        Handles {
            tools: std::array::from_fn(|_| Handle::new()),
            split: Handle::new(),
            canvas: Handle::new(),
            palette: Handle::new(),
            tile_set: Handle::new(),
            width: Handle::new(),
            height: Handle::new(),
            zoom: Handle::new(),
            status: Handle::new(),
        }
    }
}

type Lift<M> = Rc<dyn Fn(MapMsg) -> M>;

pub(super) fn build<M: 'static>(
    state: &Rc<RefCell<State>>,
    handles: &Handles<M>,
    pictures: &[String],
    lift: Lift<M>,
) -> Layout<M> {
    column()
        .child(tool_bar(handles, &lift))
        .child(view_bar(handles, &lift))
        .child(separator())
        .child(
            split(
                tile_panel(state, handles, pictures, &lift),
                column().child(
                    surface(state, &handles.canvas, &lift, map_painter, MapMsg::Canvas).fill(1),
                ),
            )
            .position(PANEL)
            .min(PANEL, Dip(200.0))
            .bind(&handles.split)
            .fill(1),
        )
        .child(status_bar(&["", "", "", ""]).bind(&handles.status))
}

/// A message of the host for the view's `msg`.
fn on<M: 'static>(lift: &Lift<M>, msg: MapMsg) -> impl Fn() -> Option<M> + 'static {
    let lift = Rc::clone(lift);
    move || Some(lift(msg))
}

fn tool_bar<M: 'static>(handles: &Handles<M>, lift: &Lift<M>) -> Layout<M> {
    let mut bar = row()
        .padding(Insets::new(Dip(8.0), Dip(8.0), Dip(8.0), Dip(2.0)))
        .gap(4)
        .align(Align::Center);
    for (tool, handle) in Tool::ALL.into_iter().zip(&handles.tools) {
        let lift = Rc::clone(lift);
        let button = toggle_button(tool.label())
            .on_toggle(move |_| lift(MapMsg::Tool(tool)))
            .bind(handle);
        bar = bar.child(button);
    }
    bar.child(vertical_separator().height(24))
        .child(
            button("Undo")
                .icon(Lucide::Undo2)
                .on_click_with(on(lift, MapMsg::Undo)),
        )
        .child(
            button("Redo")
                .icon(Lucide::Redo2)
                .on_click_with(on(lift, MapMsg::Redo)),
        )
        .child(spacer())
        .child(
            button("Save")
                .icon(Lucide::Save)
                .on_click_with(on(lift, MapMsg::Save))
                .primary(),
        )
}

/// How the map is shown: grid, screen outline and zoom.
fn view_bar<M: 'static>(handles: &Handles<M>, lift: &Lift<M>) -> Layout<M> {
    let guides = Guide::ALL.map(Guide::label);
    let (guide, grid, zoom) = (Rc::clone(lift), Rc::clone(lift), handles.zoom.clone());
    row()
        .padding(Insets::new(Dip(8.0), Dip(2.0), Dip(8.0), Dip(8.0)))
        .gap(4)
        .align(Align::Center)
        .child(
            checkbox("Grid")
                .checked(true)
                .on_toggle(move |shown| grid(MapMsg::Grid(shown))),
        )
        .child(
            combo_box(&guides)
                .on_select(move |index| guide(MapMsg::Guide(index)))
                .width(230),
        )
        .child(
            button("")
                .icon(Lucide::Minus)
                .on_click_with(on(lift, MapMsg::Zoom(-1))),
        )
        .child(label("").bind(&zoom).width(32))
        .child(
            button("")
                .icon(Lucide::Plus)
                .on_click_with(on(lift, MapMsg::Zoom(1))),
        )
}

fn tile_panel<M: 'static>(
    state: &Rc<RefCell<State>>,
    handles: &Handles<M>,
    pictures: &[String],
    lift: &Lift<M>,
) -> Layout<M> {
    let mut names = vec!["(no tile set)"];
    names.extend(pictures.iter().map(String::as_str));
    let choose = Rc::clone(lift);
    let side =
        |handle: &Handle<NumberField<M>>| number_field(1.0, 256.0, 1.0).bind(handle).width(68);
    column()
        .padding(8)
        .gap(6)
        .child(label("Tile set").caption())
        .child(
            combo_box(&names)
                .on_select(move |index| choose(MapMsg::TileSet(index)))
                .bind(&handles.tile_set),
        )
        .child(tile_zoom(lift))
        .child(
            surface(
                state,
                &handles.palette,
                lift,
                palette_painter,
                MapMsg::Palette,
            )
            .fill(1),
        )
        .child(label("Map size in tiles").caption())
        .child(
            row()
                .gap(4)
                .align(Align::Center)
                .child(side(&handles.width))
                .child(label("x"))
                .child(side(&handles.height))
                .child(spacer())
                .child(button("Resize").on_click_with(on(lift, MapMsg::Resize))),
        )
}

/// How large the tiles are shown.
fn tile_zoom<M: 'static>(lift: &Lift<M>) -> Layout<M> {
    let zoom = |icon, steps| {
        button("")
            .icon(icon)
            .on_click_with(on(lift, MapMsg::PaletteZoom(steps)))
    };
    row()
        .gap(4)
        .align(Align::Center)
        .child(label("Tiles").caption())
        .child(spacer())
        .child(zoom(Lucide::Minus, -1))
        .child(zoom(Lucide::Plus, 1))
        .child(button("Fit").on_click_with(on(lift, MapMsg::PaletteFit)))
}

/// One of the two painted grids.
fn surface<M: 'static>(
    state: &Rc<RefCell<State>>,
    handle: &Handle<Surface<M>>,
    lift: &Lift<M>,
    painter: fn(Rc<RefCell<State>>, Rc<std::cell::Cell<xui_core::Theme>>) -> Painter,
    message: fn(Pointer) -> MapMsg,
) -> xui_core::arrange::Build<Surface<M>, M> {
    let (state, lift) = (Rc::clone(state), Rc::clone(lift));
    custom(move |ui: &Ui<M>| {
        let painter = painter(state, ui.theme_handle());
        Surface::new(ui, painter, move |pointer| lift(message(pointer)))
    })
    .bind(handle)
}
