//! The window's widgets: two bars, the side panel, the canvas and a status bar.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Build, Handle, Layout, LayoutExt, build as custom, button, checkbox, column, combo_box,
    label, row, scroll, separator, split, status_bar, toggle_button, vertical_separator, wrap,
};
use xui_core::widget::{Button, ComboBox, Lucide, PartWidth, StatusBar, ToggleButton};
use xui_core::{Dip, Insets};

use super::panel::{Fields, PanelMsg, panel};
use super::state::State;
use super::view::MeshMsg;
use super::window::MeshWindowMsg;
use super::{paint, sheet};
use crate::mesh::{Kind, Solid};
use crate::widgets::{self, Surface, first_bar};

/// The width that the panel's fields need.
const PANEL: Dip = Dip(280.0);

/// The height that shows the panel's textures too.
const LEAST: Dip = Dip(540.0);

/// The widgets that change after they were made.
#[derive(Default)]
pub(super) struct Handles {
    pub kinds: [Handle<ToggleButton<MeshWindowMsg>>; 3],
    pub snap: Handle<ComboBox<MeshWindowMsg>>,
    pub canvas: Handle<Surface<MeshWindowMsg>>,
    pub fields: Fields,
    pub status: Handle<StatusBar<MeshWindowMsg>>,
}

/// How wide the parts of the status bar are.
const STATUS: [PartWidth; 4] = [
    PartWidth::Auto,
    PartWidth::Auto,
    PartWidth::Fill(2),
    PartWidth::Fill(3),
];

pub(super) type Lift = widgets::Lift<MeshWindowMsg, MeshMsg>;

pub(super) fn build(
    state: &Rc<RefCell<State>>,
    handles: &Handles,
    corner: Option<Layout<MeshWindowMsg>>,
    lift: &Lift,
) -> Layout<MeshWindowMsg> {
    let sheet = surface(state, lift, sheet::painter, |pointer| {
        MeshMsg::Panel(PanelMsg::Sheet(pointer))
    });
    // It gets the height that there is, but in a low tab it scrolls: its lists would have none.
    let panel = panel(&handles.fields, lift, sheet, state);
    let panel = scroll(row().child(panel.fill(1)).child(label("").size(0, LEAST)));
    let canvas = surface(state, lift, paint::painter, MeshMsg::Canvas);
    let canvas = column().child(canvas.bind(&handles.canvas).fill(1));
    column()
        .child(tool_bar(handles, corner, lift))
        .child(change_bar(lift))
        .child(view_bar(&state.borrow(), handles, lift))
        .child(separator())
        .child(
            split(column().child(panel.fill(1)), canvas)
                .position(PANEL)
                .min(PANEL, Dip(200.0))
                .fill(1),
        )
        .child(
            status_bar(&["", "", "", ""])
                .widths(&STATUS)
                .bind(&handles.status),
        )
}

type Painting =
    fn(Rc<RefCell<State>>, Rc<std::cell::Cell<xui_core::Theme>>) -> xui_core::backend::Painter;

fn surface(
    state: &Rc<RefCell<State>>,
    lift: &Lift,
    painter: Painting,
    msg: impl Fn(widgets::Pointer) -> MeshMsg + 'static,
) -> Build<Surface<MeshWindowMsg>, MeshWindowMsg> {
    let (state, lift) = (Rc::clone(state), Rc::clone(lift));
    custom(move |ui: &Ui<MeshWindowMsg>| {
        let painter = painter(state, ui.theme_handle());
        Surface::new(ui, painter, move |pointer| lift(msg(pointer)))
    })
}

fn command(
    lift: &Lift,
    text: &str,
    tip: &str,
    msg: MeshMsg,
) -> Build<Button<MeshWindowMsg>, MeshWindowMsg> {
    let lift = Rc::clone(lift);
    let button = button(text).tooltip(tip);
    button.on_click_with(move || Some(lift(msg)))
}

/// What a click chooses, what a new body is, and the file.
fn tool_bar(
    handles: &Handles,
    corner: Option<Layout<MeshWindowMsg>>,
    lift: &Lift,
) -> Layout<MeshWindowMsg> {
    let mut bar = wrap().gap(6).align(Align::Center);
    let keys = ["1", "2", "3"];
    for ((kind, handle), key) in Kind::ALL.into_iter().zip(&handles.kinds).zip(keys) {
        let lift = Rc::clone(lift);
        let button = toggle_button(kind.label())
            .tooltip(format!("Choose {} ({key})", kind.label().to_lowercase()))
            .on_toggle(move |_| lift(MeshMsg::Kind(kind)))
            .bind(handle);
        bar = bar.child(button);
    }
    bar = bar
        .child(vertical_separator().height(24))
        .child(label("Add:"));
    for solid in Solid::ALL {
        let tip = "Add one in the middle, a unit large";
        bar = bar.child(command(lift, solid.label(), tip, MeshMsg::Add(solid)));
    }
    let undo = command(lift, "Undo", "Take the last change back", MeshMsg::Undo);
    let redo = command(lift, "Redo", "Do it again", MeshMsg::Redo);
    let save = command(lift, "Save", "Write the file (Ctrl+S)", MeshMsg::Save);
    let bar = bar
        .child(vertical_separator().height(24))
        .child(undo.icon(Lucide::Undo2))
        .child(redo.icon(Lucide::Redo2));
    first_bar(bar, save.icon(Lucide::Save).primary(), corner)
}

/// What one does to what is chosen.
fn change_bar(lift: &Lift) -> Layout<MeshWindowMsg> {
    let all = [
        (
            "Extrude",
            "Pull faces or open edges out (E)",
            MeshMsg::Extrude,
        ),
        (
            "Cut",
            "Cut around the mesh from an edge, or a face between two points (C)",
            MeshMsg::Cut,
        ),
        ("Join", "Make one point of those chosen (J)", MeshMsg::Join),
        (
            "New face",
            "Make a face of three or four points (N)",
            MeshMsg::Fill,
        ),
        (
            "Mirror",
            "Add the other half, over x = 0 (M)",
            MeshMsg::Mirror,
        ),
        (
            "Turn over",
            "Let faces look the other way (T)",
            MeshMsg::Flip,
        ),
        ("Delete", "Take it away (Delete)", MeshMsg::Delete),
    ];
    let bar = bar(2.0, 2.0);
    all.into_iter().fold(bar, |bar, (text, tip, msg)| {
        bar.child(command(lift, text, tip, msg))
    })
}

/// How the mesh is shown, and where points snap to.
fn view_bar(state: &State, handles: &Handles, lift: &Lift) -> Layout<MeshWindowMsg> {
    let tick = |text: &str, on: bool, msg: fn(bool) -> MeshMsg| {
        let lift = Rc::clone(lift);
        checkbox(text)
            .checked(on)
            .on_toggle(move |shown| lift(msg(shown)))
    };
    let snap = Rc::clone(lift);
    let snaps = [
        "Snap: 1",
        "Snap: 1/2",
        "Snap: 1/4",
        "Snap: 1/8",
        "Snap: 1/16",
        "No snap",
    ];
    let show = command(lift, "Look at it", "All that is chosen (F)", MeshMsg::Show);
    let tip = "Look along the nearest axis (V)";
    let straight = command(lift, "Straight", tip, MeshMsg::Straight);
    bar(2.0, 8.0)
        .child(tick("Floor", state.has_floor(), MeshMsg::Floor))
        .child(tick("See through", state.through, MeshMsg::Through))
        .child(
            combo_box(&snaps)
                .on_select(move |index| snap(MeshMsg::Snap(index)))
                .bind(&handles.snap)
                .width(120),
        )
        .child(vertical_separator().height(24))
        .child(show.icon(Lucide::Eye))
        .child(straight)
        .child(label("Right button: turn. Middle: move. Shift: choose more").caption())
}

fn bar(above: f32, below: f32) -> Layout<MeshWindowMsg> {
    wrap()
        .padding(Insets::new(Dip(8.0), Dip(above), Dip(8.0), Dip(below)))
        .gap(6)
        .align(Align::Center)
}
