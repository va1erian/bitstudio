//! The panel at the side: where what is chosen is, its colours and its texture.

use std::rc::Rc;

use rivet_mir::space::{Mix, UNIT};
use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Build, Handle, Layout, LayoutExt, build as custom, button, checkbox, column, combo_box,
    edit, label, list, row, separator,
};
use xui_core::backend::WidgetId;
use xui_core::message::MouseButton;
use xui_core::widget::{CheckBox, ComboBox, Edit, Fill, HasText, ListView};

use super::layout::Lift;
use super::state::State;
use super::swatches::{self, swatch};
use super::view::{MeshMsg, MeshView};
use super::window::MeshWindowMsg;
use crate::widgets::{self, Pointer, Surface, color, find, hex, three};

/// A field for a number.
type Number = widgets::Number<MeshWindowMsg, MeshMsg>;

/// The most that a place can be from the middle, in units.
const FAR: f64 = 127.99;

/// By how many degrees faces may be bent against each other for smooth light, at first.
const SMOOTH: u8 = 60;

/// How a face can be mixed with what is behind it, in the order of the list.
const MIXES: [(Option<Mix>, &str); 3] = [
    (None, "Covers what is behind"),
    (Some(Mix::Half), "Half see-through"),
    (Some(Mix::Add), "Shines over it"),
];

/// What the panel asks for. The fields are read when the message is acted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelMsg {
    /// Put the middle of what is chosen where the fields say.
    Middle,
    /// Make it as long as the fields say.
    Long,
    /// Paint it in the colour that was typed.
    Paint,
    /// The pointer did something on the colours.
    Swatches(Pointer),
    /// Mix faces like this with what is behind them, by its place in the list.
    Mix(usize),
    /// Put faces on the texture in this row of the list; the first is none.
    Texture(usize),
    /// Lay them on their texture anew.
    Lay,
    /// The pointer did something on the texture.
    Sheet(Pointer),
    /// Have smooth light, or not.
    HasSmooth(bool),
    /// Have it over edges that are bent by as much as the field says.
    Smooth,
}

/// The widgets.
pub(super) struct Fields {
    middle: [Number; 3],
    long: [Number; 3],
    paint: Handle<Edit<MeshWindowMsg>>,
    swatches: Handle<Surface<MeshWindowMsg>>,
    mix: Handle<ComboBox<MeshWindowMsg>>,
    textures: Handle<ListView<MeshWindowMsg>>,
    pub sheet: Handle<Surface<MeshWindowMsg>>,
    has_smooth: Handle<CheckBox<MeshWindowMsg>>,
    smooth: Number,
}

impl Default for Fields {
    fn default() -> Fields {
        let number = |msg| Number::new(MeshMsg::Panel(msg));
        Fields {
            middle: std::array::from_fn(|_| number(PanelMsg::Middle)),
            long: std::array::from_fn(|_| number(PanelMsg::Long)),
            paint: Handle::new(),
            swatches: Handle::new(),
            mix: Handle::new(),
            textures: Handle::new(),
            sheet: Handle::new(),
            has_smooth: Handle::new(),
            smooth: number(PanelMsg::Smooth),
        }
    }
}

impl Fields {
    /// The fields for numbers.
    pub(super) fn numbers(&self) -> impl Iterator<Item = &Number> {
        self.middle.iter().chain(&self.long).chain([&self.smooth])
    }

    /// The field for a colour.
    pub(super) fn paint_id(&self) -> Option<WidgetId> {
        Some(self.paint.try_get()?.id())
    }

    /// The list of textures.
    pub(super) fn textures_id(&self) -> Option<WidgetId> {
        Some(self.textures.try_get()?.id())
    }

    /// The list that opens below its field.
    pub(super) fn drop_down(&self) -> &Handle<ComboBox<MeshWindowMsg>> {
        &self.mix
    }

    /// The field with this number of those that send `msg`.
    pub(super) fn find(&self, msg: MeshMsg, number: usize) -> Option<WidgetId> {
        match msg {
            MeshMsg::Panel(PanelMsg::Paint) => self.paint_id(),
            MeshMsg::Panel(PanelMsg::Swatches(_)) => Some(self.swatches.try_get()?.id()),
            MeshMsg::Panel(PanelMsg::Sheet(_)) => Some(self.sheet.try_get()?.id()),
            _ => find(self.numbers(), msg, number),
        }
    }
}

type Surfaced = Build<Surface<MeshWindowMsg>, MeshWindowMsg>;

/// The panel, with the two canvases that it is given.
pub(super) fn panel(
    fields: &Fields,
    lift: &Lift,
    sheet: Surfaced,
    state: &std::rc::Rc<std::cell::RefCell<State>>,
) -> Layout<MeshWindowMsg> {
    let names = ["x", "y", "z"];
    let send = |msg: fn(usize) -> PanelMsg| {
        let lift = Rc::clone(lift);
        move |at| lift(MeshMsg::Panel(msg(at)))
    };
    let typed = Rc::clone(lift);
    let paint = row()
        .gap(4)
        .align(Align::Center)
        .child(label("Colour").fill(1))
        .child(
            edit()
                .on_change(move |_| typed(MeshMsg::Panel(PanelMsg::Paint)))
                .bind(&fields.paint)
                .width(100),
        );
    let mix = combo_box(&MIXES.map(|(_, name)| name))
        .on_select(send(PanelMsg::Mix))
        .bind(&fields.mix);
    let textures = list()
        .column("Texture", Fill)
        .on_select(send(PanelMsg::Texture))
        .bind(&fields.textures);
    let lay = Rc::clone(lift);
    let lay = button("Lay it anew")
        .tooltip("Lay the chosen faces on all of their texture")
        .on_click_with(move || Some(lay(MeshMsg::Panel(PanelMsg::Lay))));
    let has_smooth = Rc::clone(lift);
    let smooth = row()
        .gap(4)
        .align(Align::Center)
        .child(
            checkbox("Smooth up to degrees")
                .on_toggle(move |on| has_smooth(MeshMsg::Panel(PanelMsg::HasSmooth(on))))
                .bind(&fields.has_smooth)
                .fill(1),
        )
        .child(fields.smooth.layout(lift, [0.0, 180.0], 5.0).width(76));
    column()
        .padding(8)
        .gap(6)
        .child(label("Middle of what is chosen").caption())
        .child(three(&fields.middle, names, lift, [-FAR, FAR], 0.25))
        .child(label("Its size").caption())
        .child(three(&fields.long, names, lift, [0.0, 2.0 * FAR], 0.25))
        .child(separator())
        .child(paint)
        .child(colors(lift, state).bind(&fields.swatches).height(68))
        .child(mix)
        .child(smooth)
        .child(separator())
        .child(textures.fill(2))
        .child(lay)
        .child(sheet.bind(&fields.sheet).fill(3))
}

/// The colours to choose from.
fn colors(lift: &Lift, state: &std::rc::Rc<std::cell::RefCell<State>>) -> Surfaced {
    let (lift, state) = (Rc::clone(lift), Rc::clone(state));
    custom(move |ui: &Ui<MeshWindowMsg>| {
        let painter = swatches::painter(move |size| state.borrow_mut().swatches = size);
        Surface::new(ui, painter, move |pointer| {
            lift(MeshMsg::Panel(PanelMsg::Swatches(pointer)))
        })
    })
}

impl MeshView {
    /// Acts on a message of the panel.
    pub(super) fn panel_message(&self, state: &mut State, msg: PanelMsg) {
        let fields = &self.handles.fields;
        match msg {
            PanelMsg::Middle => {
                state.let_go();
                for (axis, there) in written(&fields.middle) {
                    state.editor.put_middle(axis, there);
                }
            }
            PanelMsg::Long => {
                state.let_go();
                for (axis, long) in written(&fields.long) {
                    state.editor.stretch(axis, long);
                }
            }
            PanelMsg::Paint => {
                let text = fields.paint.try_get().map(|field| field.text());
                state.message = match color(&text.unwrap_or_default()) {
                    Some(paint) => {
                        state.editor.set_paint(paint);
                        None
                    }
                    None => Some("A colour is like #ffcc00".to_owned()),
                };
                // What is typed letter by letter must stay as it is typed.
                state.redraw();
                return;
            }
            PanelMsg::Swatches(Pointer::Down {
                x,
                y,
                button: MouseButton::Left,
                ..
            }) => {
                let place = swatches::place([x, y], state.swatches);
                state.editor.set_paint(swatch(place));
            }
            PanelMsg::Swatches(_) => return,
            PanelMsg::Mix(at) => {
                if let Some((mix, _)) = MIXES.get(at) {
                    state.does(|editor| editor.set_mix(*mix));
                }
            }
            PanelMsg::Texture(at) => put_texture(state, at),
            PanelMsg::Lay => {
                let sheet = state.editor.sheet();
                let texture = sheet.and_then(|sheet| state.editor.mesh().textures.get(sheet));
                match texture.map(|texture| texture.path.clone()) {
                    Some(path) => lay(state, &path),
                    None => state.message = Some("Choose faces with a texture first".to_owned()),
                }
            }
            PanelMsg::Sheet(pointer) => return state.sheet_pointer(pointer),
            PanelMsg::HasSmooth(on) => state.editor.set_smooth(on.then_some(SMOOTH)),
            PanelMsg::Smooth => {
                if fields.smooth.is_new()
                    && let Some(degrees) = fields.smooth.value()
                {
                    state.editor.set_smooth(Some(degrees as u8));
                }
            }
        }
        state.touch();
    }

    /// Shows what the fields are about.
    pub(super) fn show_fields(&self, ui: &Ui<MeshWindowMsg>, state: &State) {
        let fields = &self.handles.fields;
        let extent = state.extent();
        let (middle, long) = extent.unwrap_or_default();
        for (numbers, parts) in [(&fields.middle, middle), (&fields.long, long)] {
            for (number, part) in numbers.iter().zip(parts) {
                number.show(part / f64::from(UNIT));
                if let Some(id) = number.id() {
                    ui.set_enabled(id, extent.is_some());
                }
            }
        }
        if let Some(paint) = fields.paint.try_get() {
            paint.set_text(&hex(state.editor.paint));
        }
        let mesh = state.editor.mesh();
        let first = state.editor.chosen.faces(mesh).first().copied();
        let face = first.map(|face| &mesh.faces[face]);
        if let Some(mix) = fields.mix.try_get() {
            let now = face.and_then(|face| face.mix);
            let at = MIXES.iter().position(|(mix, _)| *mix == now);
            mix.select(at.unwrap_or(0));
        }
        if let Some(textures) = fields.textures.try_get() {
            let rows = std::iter::once("None").chain(state.pictures.iter().map(String::as_str));
            textures.refresh_model(rows.map(|row| vec![row.to_owned()]).collect::<Vec<_>>());
            let texture = face.and_then(|face| mesh.textures.get(face.texture?));
            let path = texture.map(|texture| &texture.path);
            let at = path.map(|path| state.pictures.iter().position(|known| known == path));
            let row = match at {
                Some(at) => at.map(|at| at + 1),
                None => face.map(|_| 0),
            };
            textures.select(row);
            if let Some(row) = row {
                textures.ensure_visible(row);
            }
        }
        if let Some(has_smooth) = fields.has_smooth.try_get() {
            CheckBox::set_checked(&has_smooth, mesh.smooth.is_some());
        }
        fields.smooth.show(f64::from(mesh.smooth.unwrap_or(SMOOTH)));
        if let Some(id) = fields.smooth.id() {
            ui.set_enabled(id, mesh.smooth.is_some());
        }
    }
}

/// The axes whose field somebody wrote another number into, in parts of a unit. The others keep
/// the digits that their field does not show.
fn written(fields: &[Number; 3]) -> Vec<(usize, f64)> {
    let new = fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.is_new());
    let parts = |field: &Number| Some(field.value()? * f64::from(UNIT));
    new.filter_map(|(axis, field)| Some((axis, parts(field)?)))
        .collect()
}

/// Puts the chosen faces on the texture in a row of the list.
fn put_texture(state: &mut State, row: usize) {
    let picture = row.checked_sub(1).map(|row| state.pictures.get(row));
    match picture {
        None => state.does(|editor| editor.take_texture()),
        Some(Some(path)) => lay(state, &path.clone()),
        Some(None) => {}
    }
}

fn lay(state: &mut State, path: &str) {
    match state.size_of(path) {
        Ok(size) => state.does(|editor| editor.put_texture(path, size)),
        Err(problem) => state.message = Some(format!("`{path}`: {problem}")),
    }
}
