//! The window's widgets: the movements, the canvas, what plays them and a status bar.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Build, Handle, Layout, LayoutExt, build as custom, button, checkbox, column, combo_box,
    label, list, row, separator, slider, split, status_bar, vertical_separator, wrap,
};
use xui_core::widget::{
    Button, CheckBox, ComboBox, Fill, ListView, Lucide, PartWidth, Slider, StatusBar,
};
use xui_core::{Dip, Insets};

use super::paint::painter;
use super::state::State;
use super::window::FigureMsg;
use crate::widgets::Surface;

/// The width of the list of movements.
const LIST: Dip = Dip(250.0);

/// How fast a movement can be played, and what that is called.
pub(super) const SPEEDS: [(&str, f64); 4] = [
    ("Speed: 1", 1.0),
    ("Speed: 1/2", 0.5),
    ("Speed: 1/4", 0.25),
    ("Speed: 1/10", 0.1),
];

/// How wide the parts of the status bar are.
const STATUS: [PartWidth; 3] = [PartWidth::Fill(2), PartWidth::Auto, PartWidth::Fill(3)];

/// The widgets that change after they were made.
#[derive(Default)]
pub(super) struct Handles {
    pub movements: Handle<ListView<FigureMsg>>,
    pub canvas: Handle<Surface<FigureMsg>>,
    pub back: Handle<Button<FigureMsg>>,
    pub play: Handle<Button<FigureMsg>>,
    pub next: Handle<Button<FigureMsg>>,
    pub place: Handle<Slider<FigureMsg>>,
    pub speed: Handle<ComboBox<FigureMsg>>,
    pub names: Handle<CheckBox<FigureMsg>>,
    pub look: Handle<Button<FigureMsg>>,
    pub status: Handle<StatusBar<FigureMsg>>,
}

pub(super) fn build(
    state: &Rc<RefCell<State>>,
    handles: &Handles,
    corner: Option<Layout<FigureMsg>>,
) -> Layout<FigureMsg> {
    let movements = list()
        .column("Movement", Fill)
        .column_right("Poses", 54)
        .column_right("Seconds", 66)
        .on_select(FigureMsg::Movement)
        .on_activate(FigureMsg::Movement)
        .bind(&handles.movements);
    column()
        .child(view_bar(&state.borrow(), handles, corner))
        .child(separator())
        .child(
            split(
                column().child(movements.fill(1)),
                column().child(canvas(state).bind(&handles.canvas).fill(1)),
            )
            .position(LIST)
            .min(Dip(160.0), Dip(200.0))
            .fill(1),
        )
        .child(separator())
        .child(play_bar(&state.borrow(), handles))
        .child(
            status_bar(&["", "", ""])
                .widths(&STATUS)
                .bind(&handles.status),
        )
}

/// How the figure is shown.
fn view_bar(
    state: &State,
    handles: &Handles,
    corner: Option<Layout<FigureMsg>>,
) -> Layout<FigureMsg> {
    let bar = wrap()
        .padding(Insets::all(Dip(8.0)))
        .gap(6)
        .align(Align::Center)
        .child(
            checkbox("Names of the parts")
                .checked(state.names)
                .on_toggle(FigureMsg::Names)
                .bind(&handles.names),
        )
        .child(vertical_separator().height(24))
        .child(
            button("Look at it")
                .icon(Lucide::Eye)
                .tooltip("All of the movement (F)")
                .on_click(FigureMsg::Show)
                .bind(&handles.look),
        )
        .child(label("Drag: turn it. Wheel: nearer").caption());
    match corner {
        Some(corner) => bar.child(corner),
        None => bar,
    }
}

/// What plays a movement.
fn play_bar(state: &State, handles: &Handles) -> Layout<FigureMsg> {
    let speeds = SPEEDS.map(|(name, _)| name);
    let speed = state.player.speed;
    let chosen = SPEEDS.iter().position(|(_, one)| *one == speed);
    let chosen = chosen.unwrap_or(0);
    let command = |text, icon, tip, msg| button(text).icon(icon).tooltip(tip).on_click(msg);
    let back = "The pose before (Left)";
    let next = "The next pose (Right)";
    row()
        .padding(Insets::all(Dip(8.0)))
        .gap(6)
        .align(Align::Center)
        .child(command("Back", Lucide::SkipBack, back, FigureMsg::Step(-1)).bind(&handles.back))
        .child(
            command(
                "Play",
                Lucide::Play,
                "Play or halt (Space)",
                FigureMsg::Play,
            )
            .bind(&handles.play),
        )
        .child(command("Next", Lucide::SkipForward, next, FigureMsg::Step(1)).bind(&handles.next))
        .child(
            slider(0.0, 1.0)
                .on_change(FigureMsg::Place)
                .then(|slider| slider.on_commit(|at| Some(FigureMsg::Placed(at))))
                .bind(&handles.place)
                .fill(1),
        )
        .child(
            combo_box(&speeds)
                .on_select(FigureMsg::Speed)
                .then(move |speeds| {
                    speeds.select(chosen);
                    speeds
                })
                .bind(&handles.speed)
                .width(120),
        )
}

fn canvas(state: &Rc<RefCell<State>>) -> Build<Surface<FigureMsg>, FigureMsg> {
    let state = Rc::clone(state);
    custom(move |ui: &Ui<FigureMsg>| Surface::new(ui, painter(state), FigureMsg::Canvas))
}
