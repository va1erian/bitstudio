//! The panel of what is placed: all that can be, and the fields of one.

use std::rc::Rc;

use rivet_space::is_name;
use rivet_space::level::{MAX_BEHIND, MAX_PLACE, PARTS, Piece, Presence};
use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, button, column, combo_box, edit, label, list, row, stack,
};
use xui_core::backend::WidgetId;
use xui_core::widget::{ComboBox, Edit, Fill, HasText, Label, ListView, Lucide};

use super::layout::{Lift, on};
use super::numbers::{Number, angle, degrees};
use super::state::State;
use super::view::{LevelMsg, LevelView};
use crate::level::{Next, Stock, Tool};
use crate::widgets::{Part, SpecFields, color, find, hex, life, part, set_value, three};

/// How a mesh is there, in the order of the list.
const PRESENCES: [(Presence, &str); 3] = [
    (Presence::Solid, "Seen, and stops one"),
    (Presence::Ghost, "Seen, and lets one through"),
    (Presence::Hidden, "Not seen, and stops one"),
];

/// What the fields of the panel ask for. They are read when the message is acted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacedMsg {
    /// Go to the place in the fields.
    At,
    /// Turn as the fields say.
    Turn,
    /// Take the colour in its field.
    Tint,
    /// Be sorted so far behind.
    Behind,
    /// Be called what its field says.
    Name,
    /// Choose how a mesh is there, by its place in the list.
    Presence(usize),
    /// Choose when a thing is there: 0 is as its kind says, then the lives.
    Life(usize),
    /// Give a thing the value in this field.
    Value(usize),
}

/// The widgets of the panel.
pub(super) struct Fields<M: 'static> {
    stock: Handle<ListView<M>>,
    title: Handle<Label<M>>,
    problem: Handle<Label<M>>,
    at: [Number<M>; 3],
    turn: [Number<M>; 3],
    tint: Handle<Edit<M>>,
    behind: Number<M>,
    name: Handle<Edit<M>>,
    presence: Handle<ComboBox<M>>,
    spec: SpecFields<M>,
    piece_part: Handle<Part<M>>,
    spec_part: Handle<Part<M>>,
}

impl<M: 'static> Default for Fields<M> {
    fn default() -> Fields<M> {
        let numbers = |msg| std::array::from_fn(|_| Number::new(LevelMsg::Placed(msg)));
        Fields {
            stock: Handle::new(),
            title: Handle::new(),
            problem: Handle::new(),
            at: numbers(PlacedMsg::At),
            turn: numbers(PlacedMsg::Turn),
            tint: Handle::new(),
            behind: Number::new(LevelMsg::Placed(PlacedMsg::Behind)),
            name: Handle::new(),
            presence: Handle::new(),
            spec: SpecFields::default(),
            piece_part: Handle::new(),
            spec_part: Handle::new(),
        }
    }
}

impl<M: 'static> Fields<M> {
    /// The fields for numbers.
    pub(super) fn numbers(&self) -> impl Iterator<Item = &Number<M>> {
        self.at.iter().chain(&self.turn).chain([&self.behind])
    }

    /// Whether a field for letters has the keyboard, which `holder` has.
    pub(super) fn hold(&self, holder: WidgetId) -> bool {
        let holds = [self.tint_id(), self.name_id()].contains(&Some(holder));
        holds || self.spec.hold(holder)
    }

    /// The field with this number of those that send `msg`.
    pub(super) fn find(&self, msg: LevelMsg, number: usize) -> Option<WidgetId> {
        match msg {
            LevelMsg::Placed(PlacedMsg::Tint) => self.tint_id(),
            LevelMsg::Placed(PlacedMsg::Name) => self.name_id(),
            LevelMsg::Placed(PlacedMsg::Presence(_)) => Some(self.presence.try_get()?.id()),
            LevelMsg::Placed(PlacedMsg::Value(index)) => self.spec.field(index),
            _ => find(self.numbers(), msg, number),
        }
    }

    /// The lists that open below their field.
    pub(super) fn drop_downs(&self) -> [&Handle<ComboBox<M>>; 2] {
        [&self.presence, self.spec.life()]
    }

    /// The list of what can be placed.
    pub(super) fn stock_id(&self) -> Option<WidgetId> {
        Some(self.stock.try_get()?.id())
    }

    fn tint_id(&self) -> Option<WidgetId> {
        Some(self.tint.try_get()?.id())
    }

    fn name_id(&self) -> Option<WidgetId> {
        Some(self.name.try_get()?.id())
    }
}

/// The panel.
pub(super) fn panel<M: 'static>(fields: &Fields<M>, lift: &Lift<M>) -> Layout<M> {
    let choose = Rc::clone(lift);
    let most = f64::from(MAX_PLACE / PARTS);
    let title = row()
        .gap(4)
        .align(Align::Center)
        .child(label("").bind(&fields.title).fill(1))
        .child(
            button("")
                .icon(Lucide::Trash2)
                .on_click_with(on(lift, LevelMsg::Delete)),
        );
    column()
        .padding(8)
        .gap(6)
        .child(label("What can be placed").caption())
        .child(
            list()
                .column("Mesh or thing", Fill)
                .column_right("Placed", 64)
                .on_select(move |row| choose(LevelMsg::Stock(row)))
                .bind(&fields.stock)
                .fill(2),
        )
        .child(title)
        .child(label("").bind(&fields.problem))
        .child(three(&fields.at, ["x", "y", "z"], lift, [-most, most], 0.5))
        .child(
            stack()
                .children((
                    part(piece_fields(fields, lift))
                        .bind(&fields.piece_part)
                        .fill(1),
                    part(spec_fields(fields, lift))
                        .bind(&fields.spec_part)
                        .fill(1),
                ))
                .fill(3),
        )
}

fn piece_fields<M: 'static>(fields: &Fields<M>, lift: &Lift<M>) -> Layout<M> {
    let presence = Rc::clone(lift);
    let turns = three(&fields.turn, ["", "", ""], lift, [-360.0, 360.0], 15.0);
    let most = f64::from(MAX_BEHIND / PARTS);
    column()
        .gap(6)
        .child(label("Turn, pitch and roll in degrees").caption())
        .child(turns)
        .child(line("Tint", PlacedMsg::Tint, &fields.tint, lift))
        .child(
            row()
                .gap(4)
                .align(Align::Center)
                .child(label("Drawn behind").width(84))
                .child(fields.behind.layout(lift, [0.0, most], 0.5).fill(1))
                .child(label("units")),
        )
        .child(line("Name", PlacedMsg::Name, &fields.name, lift))
        .child(
            combo_box(&PRESENCES.map(|(_, name)| name))
                .on_select(move |at| presence(LevelMsg::Placed(PlacedMsg::Presence(at))))
                .bind(&fields.presence),
        )
}

/// A field for letters, which sends `msg` with each of them.
fn line<M: 'static>(
    title: &str,
    msg: PlacedMsg,
    field: &Handle<Edit<M>>,
    lift: &Lift<M>,
) -> Layout<M> {
    let send = Rc::clone(lift);
    row()
        .gap(4)
        .align(Align::Center)
        .child(label(title).width(84))
        .child(
            edit()
                .on_change(move |_| send(LevelMsg::Placed(msg)))
                .bind(field)
                .fill(1),
        )
}

fn spec_fields<M: 'static>(fields: &Fields<M>, lift: &Lift<M>) -> Layout<M> {
    let (life, value) = (Rc::clone(lift), Rc::clone(lift));
    fields.spec.layout(
        move |index| life(LevelMsg::Placed(PlacedMsg::Life(index))),
        move |index| value(LevelMsg::Placed(PlacedMsg::Value(index))),
    )
}

/// The numbers of three fields.
fn all_of<T>(
    fields: &[Number<impl Sized + 'static>; 3],
    read: impl Fn(f64) -> T,
) -> Option<[T; 3]> {
    let [a, b, c] = fields.each_ref().map(Number::value);
    Some([read(a?), read(b?), read(c?)])
}

impl<M: 'static> LevelView<M> {
    /// Acts on a message of the panel.
    pub(super) fn placed_message(&self, state: &mut State, msg: PlacedMsg) {
        let fields = &self.handles.fields;
        match msg {
            PlacedMsg::At => {
                let parts = |value: f64| (value * f64::from(PARTS)).round() as i32;
                if let Some(at) = all_of(&fields.at, parts) {
                    move_target(state, at);
                }
            }
            PlacedMsg::Turn => {
                if let Some(turn) = all_of(&fields.turn, angle) {
                    state.editor.change_piece("turn", |piece| piece.turn = turn);
                }
            }
            PlacedMsg::Behind => {
                if let Some(behind) = fields.behind.parts() {
                    let behind = behind.clamp(0, MAX_BEHIND);
                    state
                        .editor
                        .change_piece("behind", |piece| piece.behind = behind);
                }
            }
            PlacedMsg::Presence(at) => {
                if let Some((presence, _)) = PRESENCES.get(at) {
                    let change = |piece: &mut Piece| piece.presence = *presence;
                    state.editor.change_piece("presence", change);
                }
            }
            PlacedMsg::Life(index) => {
                state
                    .editor
                    .change_spec("life", |spec| spec.life = life(index));
            }
            // These are typed letter by letter, and must stay as they are typed.
            PlacedMsg::Tint => {
                let text = fields.tint.try_get().map(|field| field.text());
                state.message = change_tint(state, &text.unwrap_or_default()).err();
                state.revision += 1;
                return;
            }
            PlacedMsg::Name => {
                let text = fields.name.try_get().map(|field| field.text());
                state.message = change_name(state, &text.unwrap_or_default()).err();
                state.revision += 1;
                return;
            }
            PlacedMsg::Value(index) => {
                if let Some(text) = fields.spec.text(index) {
                    state.message = change_value(state, index, &text).err();
                }
                state.revision += 1;
                return;
            }
        }
        state.touch();
    }

    /// Shows the list, and what the fields are about.
    pub(super) fn show_fields(&self, ui: &Ui<M>, state: &State) {
        let fields = &self.handles.fields;
        show_stock(fields, state);
        let editor = &state.editor;
        let places = editor.tool == Tool::Place;
        let next = editor.next.as_ref().filter(|_| places);
        let chosen = editor.selected().filter(|_| !places);
        let line = chosen.and_then(|index| state.level().placed.get(index));
        if let Some(title) = fields.title.try_get() {
            title.set_text(&headline(state, next));
        }
        let at = match (next, line) {
            (Some(next), _) => [0, next.lift, 0],
            (None, line) => line.map_or([0; 3], |line| line.what.at),
        };
        for (axis, (number, part)) in fields.at.iter().zip(at).enumerate() {
            number.show_parts(part);
            if let Some(id) = number.id() {
                // The next one goes where one clicks, but how high over it can be said.
                ui.set_enabled(id, line.is_some() || next.is_some() && axis == 1);
            }
        }
        let piece = editor.piece().map(|(_, piece)| piece);
        let spec = editor.spec();
        for (handle, shown) in [
            (&fields.piece_part, piece.is_some()),
            (&fields.spec_part, spec.is_some()),
        ] {
            if let Some(part) = handle.try_get() {
                part.show(ui, shown);
            }
        }
        if let Some(piece) = piece {
            show_piece(fields, piece);
        }
        fields.spec.show(ui, &state.looks.catalog, spec);
    }

    /// Shows what is wrong with what is in the fields.
    pub(super) fn show_problem(&self, state: &State) {
        if let Some(label) = self.handles.fields.problem.try_get() {
            label.set_text(&state.problem().unwrap_or_default());
        }
    }
}

fn show_stock<M: 'static>(fields: &Fields<M>, state: &State) {
    let Some(list) = fields.stock.try_get() else {
        return;
    };
    let rows = state.stock.iter().map(|stock| {
        let count = state.count(stock).to_string();
        vec![name(stock).to_owned(), count]
    });
    list.refresh_model(rows.collect::<Vec<Vec<String>>>());
    let row = state.stock_row();
    list.select(row);
    if let Some(row) = row {
        list.ensure_visible(row);
    }
}

fn show_piece<M: 'static>(fields: &Fields<M>, piece: &Piece) {
    for (number, turn) in fields.turn.iter().zip(piece.turn) {
        number.show(degrees(turn));
    }
    fields.behind.show_parts(piece.behind);
    if let Some(tint) = fields.tint.try_get() {
        tint.set_text(&hex(piece.tint));
    }
    if let Some(name) = fields.name.try_get() {
        name.set_text(piece.name.as_deref().unwrap_or_default());
    }
    if let Some(presence) = fields.presence.try_get() {
        let mut known = PRESENCES.iter();
        presence.select(
            known
                .position(|(one, _)| *one == piece.presence)
                .unwrap_or(0),
        );
    }
}

/// What something is called in the list.
fn name(stock: &Stock) -> &str {
    match stock {
        Stock::Mesh { path, .. } => path,
        Stock::Thing(spec) => &spec.kind,
    }
}

/// What the fields are about.
fn headline(state: &State, next: Option<&Next>) -> String {
    let short = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();
    if let Some(next) = next {
        return format!("Next: {}. Click to place it", short(name(&next.stock)));
    }
    match (state.editor.piece(), state.editor.spec()) {
        (Some((path, _)), _) => short(path),
        (None, Some(spec)) => spec.kind.clone(),
        (None, None) if state.stock.is_empty() => {
            "The project has no meshes and no things".to_owned()
        }
        (None, None) => "Nothing is chosen".to_owned(),
    }
}

/// Puts what is chosen at a place, or gives the next one its height over the ground.
fn move_target(state: &mut State, at: [i32; 3]) {
    if state.editor.tool == Tool::Place {
        if let Some(next) = &mut state.editor.next {
            next.lift = at[1];
        }
    } else if let Some(index) = state.editor.selected() {
        state.editor.move_to(index, |_| at);
    }
}

fn change_tint(state: &mut State, text: &str) -> Result<(), String> {
    let tint = color(text).ok_or("A colour is like #ffcc00")?;
    state.editor.change_piece("tint", |piece| piece.tint = tint);
    Ok(())
}

fn change_name(state: &mut State, text: &str) -> Result<(), String> {
    let text = text.trim();
    if !text.is_empty() && !is_name(text) {
        return Err("A name has letters, digits and `_`".into());
    }
    let name = (!text.is_empty()).then(|| text.to_owned());
    state.editor.change_piece("name", |piece| piece.name = name);
    Ok(())
}

fn change_value(state: &mut State, index: usize, text: &str) -> Result<(), String> {
    let kind = state.editor.spec().map(|spec| spec.kind.as_str());
    let kind = kind.and_then(|kind| state.looks.catalog.kind(kind));
    let Some(value) = kind.and_then(|kind| kind.values.get(index)).cloned() else {
        return Ok(());
    };
    let mut outcome = Ok(());
    state.editor.change_spec(&value.name, |spec| {
        outcome = set_value(spec, &value, text);
    });
    outcome
}
