//! The level view's widgets: a tool bar, the side panel, the canvas and a status bar.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, build as custom, button, checkbox, column, combo_box, label,
    separator, split, stack, status_bar, toggle_button, vertical_separator, wrap,
};
use xui_core::widget::{ComboBox, Lucide, PartWidth, Split, StatusBar, ToggleButton};
use xui_core::{Dip, Insets};

use super::fields::{Fields, panel};
use super::paint::painter;
use super::settings::{Settings, settings_panel};
use super::state::State;
use super::view::LevelMsg;
use crate::level::Tool;
use crate::widgets::{self, Part, Surface, first_bar, part};

/// The width that the panel's fields need.
const PANEL: Dip = Dip(280.0);

/// The widgets the view changes after mounting.
pub(super) struct Handles<M: 'static> {
    pub tools: [Handle<ToggleButton<M>>; 3],
    pub snap: Handle<ComboBox<M>>,
    pub split: Handle<Split<M>>,
    pub canvas: Handle<Surface<M>>,
    pub placed_part: Handle<Part<M>>,
    pub settings_part: Handle<Part<M>>,
    pub fields: Fields<M>,
    pub settings: Settings<M>,
    pub status: Handle<StatusBar<M>>,
}

impl<M: 'static> Default for Handles<M> {
    fn default() -> Handles<M> {
        Handles {
            tools: std::array::from_fn(|_| Handle::new()),
            snap: Handle::new(),
            split: Handle::new(),
            canvas: Handle::new(),
            placed_part: Handle::new(),
            settings_part: Handle::new(),
            fields: Fields::default(),
            settings: Settings::default(),
            status: Handle::new(),
        }
    }
}

/// How wide the parts of the status bar are. How full the list is takes the most words.
const STATUS: [PartWidth; 4] = [
    PartWidth::Auto,
    PartWidth::Fill(3),
    PartWidth::Auto,
    PartWidth::Fill(2),
];

pub(super) type Lift<M> = widgets::Lift<M, LevelMsg>;

pub(super) fn build<M: 'static>(
    state: &Rc<RefCell<State>>,
    handles: &Handles<M>,
    corner: Option<Layout<M>>,
    lift: &Lift<M>,
) -> Layout<M> {
    let side = column().child(
        stack()
            .children((
                part(panel(&handles.fields, lift))
                    .bind(&handles.placed_part)
                    .fill(1),
                part(settings_panel(&handles.settings, lift))
                    .bind(&handles.settings_part)
                    .fill(1),
            ))
            .fill(1),
    );
    column()
        .child(tool_bar(handles, corner, lift))
        .child(view_bar(&state.borrow(), handles, lift))
        .child(separator())
        .child(
            split(side, column().child(canvas(state, handles, lift).fill(1)))
                .position(PANEL)
                .min(PANEL, Dip(200.0))
                .bind(&handles.split)
                .fill(1),
        )
        .child(
            status_bar(&["", "", "", ""])
                .widths(&STATUS)
                .bind(&handles.status),
        )
}

/// A message of the host for the view's `msg`.
pub(super) fn on<M: 'static>(lift: &Lift<M>, msg: LevelMsg) -> impl Fn() -> Option<M> + 'static {
    let lift = Rc::clone(lift);
    move || Some(lift(msg))
}

/// What the button of a tool shows.
fn icon(tool: Tool) -> Lucide {
    match tool {
        Tool::Choose => Lucide::MousePointer2,
        Tool::Place => Lucide::Plus,
        Tool::Light => Lucide::Mountain,
    }
}

fn tool_bar<M: 'static>(
    handles: &Handles<M>,
    corner: Option<Layout<M>>,
    lift: &Lift<M>,
) -> Layout<M> {
    let mut bar = wrap().gap(4).align(Align::Center);
    for (tool, handle) in Tool::ALL.into_iter().zip(&handles.tools) {
        let lift = Rc::clone(lift);
        let button = toggle_button(tool.label())
            .icon(icon(tool))
            .on_toggle(move |_| lift(LevelMsg::Tool(tool)))
            .bind(handle);
        bar = bar.child(button);
    }
    let command = |text, icon, msg| button(text).icon(icon).on_click_with(on(lift, msg));
    let bar = bar
        .child(vertical_separator().height(24))
        .child(command("Undo", Lucide::Undo2, LevelMsg::Undo))
        .child(command("Redo", Lucide::Redo2, LevelMsg::Redo));
    let save = command("Save", Lucide::Save, LevelMsg::Save).primary();
    first_bar(bar, save, corner)
}

/// How the level is shown, and where things snap to.
fn view_bar<M: 'static>(state: &State, handles: &Handles<M>, lift: &Lift<M>) -> Layout<M> {
    let tick = |text: &str, on: bool, msg: fn(bool) -> LevelMsg| {
        let lift = Rc::clone(lift);
        checkbox(text)
            .checked(on)
            .on_toggle(move |shown| lift(msg(shown)))
    };
    let snap = Rc::clone(lift);
    let snaps = ["Snap: 2", "Snap: 1", "Snap: 0.5", "Snap: 0.25", "No snap"];
    wrap()
        .padding(Insets::new(Dip(8.0), Dip(2.0), Dip(8.0), Dip(8.0)))
        .gap(8)
        .align(Align::Center)
        .child(tick("Fog", state.fog, LevelMsg::Fog))
        .child(tick("Grid", state.grid, LevelMsg::Grid))
        .child(tick("Screen", state.frame, LevelMsg::Frame))
        .child(
            combo_box(&snaps)
                .on_select(move |index| snap(LevelMsg::Snap(index)))
                .bind(&handles.snap)
                .width(120),
        )
        .child(vertical_separator().height(24))
        .child(
            button("Look at it")
                .icon(Lucide::Eye)
                .on_click_with(on(lift, LevelMsg::Show)),
        )
        .child(
            button("From above")
                .icon(Lucide::Grid3x3)
                .on_click_with(on(lift, LevelMsg::LookDown)),
        )
        .child(label("Right button: look round. W A S D Q E: walk").caption())
}

fn canvas<M: 'static>(
    state: &Rc<RefCell<State>>,
    handles: &Handles<M>,
    lift: &Lift<M>,
) -> xui_core::arrange::Build<Surface<M>, M> {
    let (state, lift) = (Rc::clone(state), Rc::clone(lift));
    custom(move |ui: &Ui<M>| {
        let painter = painter(state, ui.theme_handle());
        Surface::new(ui, painter, move |pointer| lift(LevelMsg::Canvas(pointer)))
    })
    .bind(&handles.canvas)
}
