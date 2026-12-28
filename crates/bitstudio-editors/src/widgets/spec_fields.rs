//! The fields of a thing that are the same in maps and levels: when it is there, and the
//! values that its kind takes.

use rivet_assets::{Life, ThingSpec};
use xui_core::app::Ui;
use xui_core::arrange::{Align, Handle, Layout, LayoutExt, column, combo_box, edit, label, row};
use xui_core::backend::WidgetId;
use xui_core::widget::{ComboBox, Edit, HasText, Label};

use crate::catalog::{Catalog, KindValue};

/// The most values of a thing there are fields for.
const VALUES: usize = 8;

/// The name of a value, and what it is.
type ValueRow<M> = (Handle<Label<M>>, Handle<Edit<M>>);

/// The widgets.
pub(crate) struct SpecFields<M: 'static> {
    life: Handle<ComboBox<M>>,
    lives: Handle<Label<M>>,
    values: [ValueRow<M>; VALUES],
    more: Handle<Label<M>>,
}

impl<M: 'static> Default for SpecFields<M> {
    fn default() -> SpecFields<M> {
        SpecFields {
            life: Handle::new(),
            lives: Handle::new(),
            values: std::array::from_fn(|_| (Handle::new(), Handle::new())),
            more: Handle::new(),
        }
    }
}

impl<M: 'static> SpecFields<M> {
    /// Their layout. `life` is the message of a choice in the list, see [`life`], and `value`
    /// that of the field with this number, whose [`text`](SpecFields::text) changed.
    pub(crate) fn layout(
        &self,
        life: impl Fn(usize) -> M + 'static,
        value: impl Fn(usize) -> M + Clone + 'static,
    ) -> Layout<M> {
        let mut lives = vec!["As the code says"];
        lives.extend(Life::ALL.map(life_label));
        let life = combo_box(&lives).on_select(life).bind(&self.life);
        let mut all = column().gap(6).child(
            column()
                .gap(4)
                .child(label("").bind(&self.lives))
                .child(life),
        );
        for (index, (name, field)) in self.values.iter().enumerate() {
            let value = value.clone();
            all = all.child(
                row()
                    .gap(4)
                    .align(Align::Center)
                    .child(label("").bind(name).width(84))
                    .child(edit().on_change(move |_| value(index)).bind(field).fill(1)),
            );
        }
        all.child(label("").bind(&self.more))
    }

    /// What is in the field of a value.
    pub(crate) fn text(&self, index: usize) -> Option<String> {
        let (_, field) = self.values.get(index)?;
        Some(field.try_get()?.text())
    }

    /// The field of a value.
    pub(crate) fn field(&self, index: usize) -> Option<WidgetId> {
        let (_, field) = self.values.get(index)?;
        Some(field.try_get()?.id())
    }

    /// The list of when it is there.
    pub(crate) fn life(&self) -> &Handle<ComboBox<M>> {
        &self.life
    }

    /// Whether one of them has the keyboard, which `holder` has.
    pub(crate) fn hold(&self, holder: WidgetId) -> bool {
        (0..VALUES).any(|index| self.field(index) == Some(holder))
    }

    /// Shows a thing, or nothing.
    pub(crate) fn show(&self, ui: &Ui<M>, catalog: &Catalog, spec: Option<&ThingSpec>) {
        if let Some(life) = self.life.try_get() {
            let own = spec.and_then(|spec| spec.life);
            let at = own.and_then(|own| Life::ALL.iter().position(|&life| life == own));
            life.select(at.map_or(0, |at| at + 1));
        }
        if let Some(lives) = self.lives.try_get() {
            let life = spec.map(|spec| life_label(catalog.life(spec)).to_lowercase());
            let life = life.map(|life| format!("It is there: {life}"));
            lives.set_text(&life.unwrap_or_default());
        }
        let kind = spec.and_then(|spec| catalog.kind(&spec.kind));
        let values = kind.map_or(&[][..], |kind| &kind.values);
        for (index, (name, field)) in self.values.iter().enumerate() {
            let (Some(name), Some(field)) = (name.try_get(), field.try_get()) else {
                continue;
            };
            let value = values.get(index);
            ui.set_visible(name.id(), value.is_some());
            ui.set_visible(field.id(), value.is_some());
            if let Some(value) = value {
                name.set_text(&value.name);
                let own = spec.and_then(|spec| spec.value(&value.name));
                field.set_text(own.or(value.usual.as_deref()).unwrap_or_default());
            }
        }
        if let Some(more) = self.more.try_get() {
            let hidden = values.len().saturating_sub(VALUES);
            ui.set_visible(more.id(), hidden > 0);
            more.set_text(&format!("{hidden} more only in the file"));
        }
    }
}

/// The life at a place of the list: the first is what the kind says.
pub(crate) fn life(index: usize) -> Option<Life> {
    Life::ALL.get(index.checked_sub(1)?).copied()
}

/// Gives a thing the value that was typed, or says why not. The usual value is left to the
/// code, which then can change it for all.
pub(crate) fn set_value(spec: &mut ThingSpec, value: &KindValue, text: &str) -> Result<(), String> {
    let own = Some(text).filter(|text| value.usual.as_deref() != Some(text.trim()));
    let name = &value.name;
    match spec.set_value(name, own) {
        true => Ok(()),
        false => Err(format!(
            "`{name}`: a value is one word or call, like 12, A::B or f(1, 2)"
        )),
    }
}

/// What a life means, for people.
fn life_label(life: Life) -> &'static str {
    match life {
        Life::Near => "Near the camera, once",
        Life::Again => "Near the camera, comes back",
        Life::Always => "Always",
    }
}
