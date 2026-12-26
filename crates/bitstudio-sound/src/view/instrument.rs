//! The panel of an instrument: how its notes are played, and its voice.

use std::cell::{Cell as Shared, RefCell};
use std::sync::Arc;

use rivet_compiler::settings::OPERATOR;
use rivet_mir::instruments::carriers;
use xui_core::app::Ui;
use xui_core::arrange::{Handle, Layout, LayoutExt, ScrollBuild, column, label, row, scroll};
use xui_core::backend::WidgetId;
use xui_core::widget::{HasText, Label, Placeable, ScrollView};
use xui_core::{Dip, Px};

use super::algorithm::Algorithms;
use super::buttons::Buttons;
use super::cells;
use super::envelope::{Envelopes, Shape as Envelope};
use super::fields::Fields;
use super::msg::Action;
use super::surface::{Surface, surface};
use super::{Look, SoundMsg};
use crate::model::{Fm, Instrument};

/// The height of a row of settings, in dips.
pub(super) const FIELDS: f32 = 38.0;
/// How far a notch of the wheel scrolls.
const NOTCH: Dip = Dip(48.0);

/// The height of the buttons.
const BUTTON: f32 = 28.0;

/// The panel.
pub(super) struct InstrumentView<M: 'static> {
    scroll: Handle<ScrollView<M>>,
    title: Handle<Label<M>>,
    copy: Handle<Surface<M, Buttons>>,
    manner: Handle<Surface<M, Fields>>,
    fm_fields: Handle<Surface<M, Fields>>,
    algorithms: Handle<Surface<M, Algorithms>>,
    operators: Handle<Surface<M, Envelopes>>,
    operator: Handle<Surface<M, Fields>>,
    more: Handle<Surface<M, Fields>>,
    shown: RefCell<Option<Arc<Instrument>>>,
    /// The operator whose settings are shown.
    at: Shared<usize>,
}

impl<M: 'static> Default for InstrumentView<M> {
    fn default() -> InstrumentView<M> {
        InstrumentView {
            scroll: Handle::new(),
            title: Handle::new(),
            copy: Handle::new(),
            manner: Handle::new(),
            fm_fields: Handle::new(),
            algorithms: Handle::new(),
            operators: Handle::new(),
            operator: Handle::new(),
            more: Handle::new(),
            shown: RefCell::new(None),
            at: Shared::new(0),
        }
    }
}

impl<M: Clone + 'static> InstrumentView<M> {
    pub fn layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> ScrollBuild<M> {
        let title = row().gap(8).children((
            label("").bind(&self.title).fill(1),
            surface(&self.copy, map.clone()).width(160),
        ));
        // Without panels inside: measuring those takes twice as long with each
        // that is in another.
        let all = column().padding(6).gap(6).children((
            title.height(BUTTON),
            surface(&self.manner, map.clone()).height(FIELDS),
            self.fm_layout(map),
        ));
        scroll(all).bind(&self.scroll)
    }

    fn fm_layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Layout<M> {
        column().gap(6).children((
            surface(&self.fm_fields, map.clone()).height(FIELDS),
            surface(&self.algorithms, map.clone()).height(58),
            surface(&self.operators, map.clone()).height(72),
            surface(&self.operator, map.clone()).height(FIELDS),
            surface(&self.more, map).height(FIELDS),
        ))
    }

    /// The node of the panel.
    pub fn id(&self) -> WidgetId {
        self.scroll.get().id()
    }

    /// Hides what the instrument does not have, or what cannot be done with it.
    fn show_parts(&self, ui: &Ui<M>, instrument: &Instrument) {
        let fm = instrument.fm.as_ref().map(|fm| fm.noise.on);
        let copy = vec![("Make my own copy", Action::Copy)];
        self.copy.get().with(|face| face.show(copy));
        ui.set_visible(self.copy.get().id(), instrument.builtin);
        ui.set_visible(self.fm_fields.get().id(), fm.is_some());
        let tone = fm == Some(false);
        ui.set_visible(self.algorithms.get().id(), tone);
        ui.set_visible(self.operators.get().id(), tone);
        ui.set_visible(self.operator.get().id(), tone);
        ui.set_visible(self.more.get().id(), tone);
    }

    pub fn show(&self, ui: &Ui<M>, instrument: &Arc<Instrument>) {
        let old = self.shown.replace(Some(instrument.clone()));
        if old.as_ref() == Some(instrument) {
            return;
        }
        if old.is_none_or(|old| old.name != instrument.name) {
            self.at.set(0);
            self.scroll.get().scroll_to(Px(0));
        }
        self.refresh(ui);
    }

    fn refresh(&self, ui: &Ui<M>) {
        let Some(instrument) = self.shown.borrow().clone() else {
            return;
        };
        let fixed = instrument.builtin;
        self.title.get().set_text(&match fixed {
            true => format!("{} is built in, so it is locked", instrument.name),
            false => instrument.name.clone(),
        });
        self.show_parts(ui, &instrument);
        let cells = cells::manner(&instrument);
        self.manner.get().with(|fields| fields.show(cells, fixed));
        if let Some(fm) = &instrument.fm {
            self.show_fm(fm, fixed);
        }
        self.scroll.get().relayout();
    }

    fn show_fm(&self, fm: &Fm, fixed: bool) {
        let cells = cells::fm(fm);
        self.fm_fields
            .get()
            .with(|fields| fields.show(cells, fixed));
        let algorithm = &fm.settings[0];
        self.algorithms
            .get()
            .with(|face| face.show(&fm.place, algorithm, fixed));
        let heard = carriers(algorithm.number.clamp(0, 7) as u8);
        let shapes = fm
            .operators
            .iter()
            .enumerate()
            .map(|(at, values)| Envelope {
                title: format!("Operator {}", at + 1),
                place: fm.place.block(at),
                fields: std::array::from_fn(|at| OPERATOR[at]),
                values: std::array::from_fn(|at| values[at].clone()),
                heard: heard >> at & 1 == 1,
            });
        let at = self.at.get().min(fm.operators.len().saturating_sub(1));
        let shapes = shapes.collect();
        self.operators
            .get()
            .with(|face| face.show(shapes, at, fixed));
        let (pictured, more) = cells::operator(fm, at);
        self.operator
            .get()
            .with(|fields| fields.show(pictured, fixed));
        self.more.get().with(|fields| fields.show(more, fixed));
    }

    /// Shows another operator, or what is further down.
    pub fn look(&self, ui: &Ui<M>, look: Look) {
        match look {
            Look::Operator(at) => self.at.set(at),
            Look::Scroll(notches) => {
                let scroll = self.scroll.get();
                let step = NOTCH.to_px(ui.dpi()).value();
                scroll.scroll_to(Px(scroll.offset().value() + notches * step));
                return;
            }
            // The others are for songs.
            _ => return,
        }
        self.refresh(ui);
    }

    /// Shows the button that makes a copy.
    pub fn show_copy(&self) {
        self.scroll.get().scroll_to(Px(0));
    }
}
