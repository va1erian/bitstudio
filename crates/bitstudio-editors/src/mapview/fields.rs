//! The panel of the things tool: the kinds, and the fields of one thing.

use std::rc::Rc;

use rivet_assets::{Life, MAX_MARGIN, MAX_PLACE, Map, Thing};
use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, button, column, combo_box, edit, label, list, number_field,
    row, separator, spacer,
};
use xui_core::backend::WidgetId;
use xui_core::widget::{ComboBox, Edit, Fill, HasText, Label, ListView, Lucide, NumberField};

use super::layout::{Lift, on};
use super::level::life_label;
use super::state::State;
use super::view::{MapMsg, MapView};

/// The most values of a thing there are fields for.
const VALUES: usize = 8;

/// What the panel of the things tool asks for. The fields are read when the
/// message is acted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThingMsg {
    /// Place this kind from now on, by its place in the list.
    Kind(usize),
    /// Move the chosen thing to the place in the fields.
    Place,
    /// Choose when the thing is there: 0 is as its kind says, then the lives.
    Life(usize),
    /// Give the thing the value in this field.
    Value(usize),
    /// Take the chosen thing away.
    Delete,
    /// Move the chosen thing or the camera by this many steps.
    Nudge(i32, i32),
    /// Choose the grid for placing, by its place in [`Map::SNAPS`].
    Snap(usize),
    /// Take the margin in its field.
    Margin,
}

/// The name of a value, and what it is.
type ValueRow<M> = (Handle<Label<M>>, Handle<Edit<M>>);

/// The widgets of the panel.
pub(super) struct ThingHandles<M: 'static> {
    kinds: Handle<ListView<M>>,
    title: Handle<Label<M>>,
    x: Handle<NumberField<M>>,
    y: Handle<NumberField<M>>,
    life: Handle<ComboBox<M>>,
    lives: Handle<Label<M>>,
    values: [ValueRow<M>; VALUES],
    more: Handle<Label<M>>,
    snap: Handle<ComboBox<M>>,
    margin: Handle<NumberField<M>>,
}

impl<M: 'static> Default for ThingHandles<M> {
    fn default() -> ThingHandles<M> {
        ThingHandles {
            kinds: Handle::new(),
            title: Handle::new(),
            x: Handle::new(),
            y: Handle::new(),
            life: Handle::new(),
            lives: Handle::new(),
            values: std::array::from_fn(|_| (Handle::new(), Handle::new())),
            more: Handle::new(),
            snap: Handle::new(),
            margin: Handle::new(),
        }
    }
}

/// The panel.
pub(super) fn panel<M: 'static>(handles: &ThingHandles<M>, lift: &Lift<M>) -> Layout<M> {
    let choose = Rc::clone(lift);
    let mut panel = column()
        .padding(8)
        .gap(6)
        .child(label("Placeable Things").caption())
        .child(
            list()
                .column("Thing", Fill)
                .column_right("Placed", 64)
                .on_select(move |row| choose(MapMsg::Thing(ThingMsg::Kind(row))))
                .bind(&handles.kinds)
                .fill(1),
        )
        .child(label("").bind(&handles.title))
        .child(place_row(handles, lift))
        .child(life_box(handles, lift));
    for (index, (name, value)) in handles.values.iter().enumerate() {
        let changed = Rc::clone(lift);
        panel = panel.child(
            row()
                .gap(4)
                .align(Align::Center)
                .child(label("").bind(name).width(84))
                .child(
                    edit()
                        .on_change(move |_| changed(MapMsg::Thing(ThingMsg::Value(index))))
                        .bind(value)
                        .fill(1),
                ),
        );
    }
    panel
        .child(label("").bind(&handles.more))
        .child(separator())
        .child(grid_row(handles, lift))
        .child(margin_row(handles, lift))
}

fn place_row<M: 'static>(handles: &ThingHandles<M>, lift: &Lift<M>) -> Layout<M> {
    let side = |handle: &Handle<NumberField<M>>| {
        let changed = Rc::clone(lift);
        number_field(0.0, f64::from(MAX_PLACE), 1.0)
            .on_change(move |_| changed(MapMsg::Thing(ThingMsg::Place)))
            .bind(handle)
            .width(76)
    };
    row()
        .gap(4)
        .align(Align::Center)
        .child(label("x"))
        .child(side(&handles.x))
        .child(label("y"))
        .child(side(&handles.y))
        .child(spacer())
        .child(
            button("")
                .icon(Lucide::Trash2)
                .on_click_with(on(lift, MapMsg::Thing(ThingMsg::Delete))),
        )
}

fn life_box<M: 'static>(handles: &ThingHandles<M>, lift: &Lift<M>) -> Layout<M> {
    let mut lives = vec!["As the code says"];
    lives.extend(Life::ALL.map(life_label));
    let changed = Rc::clone(lift);
    column().gap(4).child(label("").bind(&handles.lives)).child(
        combo_box(&lives)
            .on_select(move |index| changed(MapMsg::Thing(ThingMsg::Life(index))))
            .bind(&handles.life),
    )
}

fn grid_row<M: 'static>(handles: &ThingHandles<M>, lift: &Lift<M>) -> Layout<M> {
    let names = Map::SNAPS.map(|side| format!("{side} px"));
    let changed = Rc::clone(lift);
    row()
        .gap(4)
        .align(Align::Center)
        .child(label("Place on a grid of"))
        .child(spacer())
        .child(
            combo_box(&names.each_ref().map(String::as_str))
                .on_select(move |index| changed(MapMsg::Thing(ThingMsg::Snap(index))))
                .bind(&handles.snap)
                .width(84),
        )
}

fn margin_row<M: 'static>(handles: &ThingHandles<M>, lift: &Lift<M>) -> Layout<M> {
    let changed = Rc::clone(lift);
    row()
        .gap(4)
        .align(Align::Center)
        .child(label("Near is, beyond the screen"))
        .child(spacer())
        .child(
            number_field(0.0, f64::from(MAX_MARGIN), 8.0)
                .on_change(move |_| changed(MapMsg::Thing(ThingMsg::Margin)))
                .bind(&handles.margin)
                .width(76),
        )
}

fn number<M: 'static>(field: &Handle<NumberField<M>>) -> Option<i16> {
    Some(field.try_get()?.value().round() as i16)
}

impl<M: 'static> MapView<M> {
    /// Acts on a message of the panel.
    pub(super) fn thing_message(&self, state: &mut State, msg: ThingMsg) {
        let handles = &self.handles.things;
        match msg {
            ThingMsg::Kind(index) => state.choose_kind(index),
            ThingMsg::Place => self.apply_place(state),
            ThingMsg::Life(index) => {
                let life = index.checked_sub(1).and_then(|i| Life::ALL.get(i).copied());
                state.change_target(None, |thing| thing.life = life);
                state.touch_level();
            }
            ThingMsg::Value(index) => {
                let field = handles
                    .values
                    .get(index)
                    .and_then(|(_, edit)| edit.try_get());
                if let Some(field) = field {
                    set_value(state, index, &field.text());
                }
            }
            // The other tools do not show which thing is chosen.
            ThingMsg::Delete if !state.editor.tool.is_for_level() => {}
            ThingMsg::Delete => {
                state.finish_drag();
                state.level.placing.remove(&mut state.editor.document);
                state.touch_level();
            }
            ThingMsg::Nudge(dx, dy) => state.nudge(dx, dy),
            ThingMsg::Snap(index) => {
                if let Some(&snap) = Map::SNAPS.get(index) {
                    state.editor.document.change(|map| map.snap = snap);
                }
            }
            ThingMsg::Margin => self.apply_margin(state),
        }
    }

    fn apply_place(&self, state: &mut State) {
        let handles = &self.handles.things;
        if let (Some(x), Some(y)) = (number(&handles.x), number(&handles.y)) {
            state.change_target(None, |thing| (thing.x, thing.y) = (x, y));
        }
    }

    fn apply_margin(&self, state: &mut State) {
        if let Some(margin) = number(&self.handles.things.margin) {
            let margin = margin.unsigned_abs().min(MAX_MARGIN);
            state.editor.document.change(|map| map.margin = margin);
            state.revision += 1;
        }
    }

    /// A number typed into a field counts once the field loses the focus, which
    /// must happen before the fields show another thing.
    pub(super) fn finish_typing(&self, ui: &Ui<M>) {
        let handles = &self.handles.things;
        let holder = ui.focus_holder();
        let typing = |field: &Handle<NumberField<M>>| {
            holder.is_some() && field.try_get().map(|field| field.id()) == holder
        };
        let place = typing(&handles.x) || typing(&handles.y);
        let margin = typing(&handles.margin);
        if !(place || margin) {
            return;
        }
        if let Some(canvas) = self.handles.canvas.try_get() {
            ui.focus(canvas.id());
        }
        let mut state = self.state.borrow_mut();
        if place {
            self.apply_place(&mut state);
        } else {
            self.apply_margin(&mut state);
        }
    }

    /// Whether the keyboard is in a field whose number counts only once it
    /// loses the focus.
    pub(super) fn is_typing_number(&self, ui: &Ui<M>) -> bool {
        let Some(holder) = ui.focus_holder() else {
            return false;
        };
        let handles = &self.handles.things;
        let (width, height) = (&self.handles.width, &self.handles.height);
        let numbers = [&handles.x, &handles.y, &handles.margin, width, height];
        let number = |f: &Handle<NumberField<M>>| f.try_get().is_some_and(|f| f.id() == holder);
        numbers.into_iter().any(number)
    }

    /// Whether the keyboard writes into a field.
    pub fn is_typing(&self, ui: &Ui<M>) -> bool {
        let Some(holder) = ui.focus_holder() else {
            return false;
        };
        let handles = &self.handles.things;
        let text = |f: &Handle<Edit<M>>| f.try_get().is_some_and(|f| f.id() == holder);
        self.is_typing_number(ui) || handles.values.iter().any(|(_, f)| text(f))
    }

    /// Where on the window the middle of the field of value `index` is, for a
    /// host that drives the view with injected input.
    pub fn value_point(&self, ui: &Ui<M>, index: usize) -> Option<(i32, i32)> {
        let state = self.state.borrow();
        let kind = state.level.kind_of(state.target()?)?;
        kind.values.get(index)?;
        let (_, field) = self.handles.things.values.get(index)?;
        self.middle(ui, field.try_get()?.id())
    }

    /// Where on the window the middle of the field with a thing's x is.
    pub fn place_point(&self, ui: &Ui<M>) -> Option<(i32, i32)> {
        self.middle(ui, self.handles.things.x.try_get()?.id())
    }

    fn middle(&self, ui: &Ui<M>, id: WidgetId) -> Option<(i32, i32)> {
        let bounds = self.in_panel(ui, id)?;
        Some((
            (bounds.left + bounds.right) / 2,
            (bounds.top + bounds.bottom) / 2,
        ))
    }

    /// How many things there are with the camera where it is, and how many the
    /// level has.
    pub fn alive(&self) -> (usize, usize) {
        self.state.borrow().alive()
    }

    /// Brings the panel up to date. What is typed is only replaced when the
    /// fields show something else.
    pub(super) fn sync_things(&self, ui: &Ui<M>, state: &State) {
        let handles = &self.handles.things;
        let map = state.editor.document.map();
        if self.shown_things.replace(map.things.clone()) != map.things
            || self.shown_fields.get() != state.level.fields
        {
            self.show_kinds(state);
        }
        if let Some(snap) = handles.snap.try_get() {
            snap.select(Map::SNAPS.iter().position(|&s| s == map.snap).unwrap_or(0));
        }
        if self.shown_fields.replace(state.level.fields) == state.level.fields {
            return;
        }
        if let Some(margin) = handles.margin.try_get() {
            margin.set_value(f64::from(map.margin));
        }
        self.show_target(ui, state);
    }

    fn show_kinds(&self, state: &State) {
        let Some(kinds) = self.handles.things.kinds.try_get() else {
            return;
        };
        let things = &state.editor.document.map().things;
        let rows = state.level.catalog.kinds().iter().map(|kind| {
            let placed = things.iter().filter(|thing| thing.kind == kind.name);
            vec![kind.name.clone(), placed.count().to_string()]
        });
        kinds.refresh_model(rows.collect::<Vec<Vec<String>>>());
        let target = state.target().map(|thing| thing.kind.as_str());
        let mut names = state.level.catalog.kinds().iter();
        kinds.select(names.position(|kind| Some(kind.name.as_str()) == target));
    }

    /// Shows the chosen thing, or the next one to place.
    fn show_target(&self, ui: &Ui<M>, state: &State) {
        let handles = &self.handles.things;
        let map = state.editor.document.map();
        let chosen = state.level.placing.selected(map).is_some();
        let target = state.target();
        if let Some(title) = handles.title.try_get() {
            title.set_text(&match target {
                Some(thing) if chosen => format!("The chosen {}", thing.kind),
                Some(thing) => format!("The next {}: click to place it", thing.kind),
                None => "No function in the code has `@place`".to_string(),
            });
        }
        for (field, value) in [
            (&handles.x, target.map_or(0, |thing| thing.x)),
            (&handles.y, target.map_or(0, |thing| thing.y)),
        ] {
            if let Some(field) = field.try_get() {
                field.set_value(f64::from(value));
                ui.set_enabled(field.id(), chosen);
            }
        }
        if let Some(life) = handles.life.try_get() {
            let own = target.and_then(|thing| thing.life);
            let at = own.and_then(|own| Life::ALL.iter().position(|&life| life == own));
            life.select(at.map_or(0, |at| at + 1));
        }
        if let Some(lives) = handles.lives.try_get() {
            let life = target.map(|thing| state.level.catalog.life(thing));
            let life = life.map(|life| format!("It is there: {}", life_label(life).to_lowercase()));
            lives.set_text(&life.unwrap_or_default());
        }
        self.show_values(ui, state, target);
    }

    fn show_values(&self, ui: &Ui<M>, state: &State, target: Option<&Thing>) {
        let kind = target.and_then(|thing| state.level.kind_of(thing));
        let values = kind.map_or(&[][..], |kind| &kind.values);
        for (index, (name, field)) in self.handles.things.values.iter().enumerate() {
            let (Some(name), Some(field)) = (name.try_get(), field.try_get()) else {
                continue;
            };
            let value = values.get(index);
            ui.set_visible(name.id(), value.is_some());
            ui.set_visible(field.id(), value.is_some());
            if let Some(value) = value {
                name.set_text(&value.name);
                let own = target.and_then(|thing| thing.value(&value.name));
                field.set_text(own.or(value.usual.as_deref()).unwrap_or_default());
            }
        }
        if let Some(more) = self.handles.things.more.try_get() {
            let hidden = values.len().saturating_sub(VALUES);
            ui.set_visible(more.id(), hidden > 0);
            more.set_text(&format!("{hidden} more only in the file"));
        }
    }
}

/// Gives the thing in the fields the value typed into field `index`. The usual
/// value is left to the code, which then can change it for all.
fn set_value(state: &mut State, index: usize, text: &str) {
    let kind = state.target().and_then(|thing| state.level.kind_of(thing));
    let value = kind.and_then(|kind| kind.values.get(index));
    let Some(value) = value.cloned() else {
        return;
    };
    let name = value.name;
    let own = Some(text).filter(|text| value.usual.as_deref() != Some(text.trim()));
    let mut kept = true;
    state.change_target(Some(&name), |thing| {
        kept = thing.set_value(&name, own);
    });
    state.message = (!kept).then(|| format!("`{name}`: a value is one word, like 12 or A::B"));
}
