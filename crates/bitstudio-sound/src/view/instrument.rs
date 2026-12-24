//! The panel of an instrument: how its notes are played, and its two parts.

use std::cell::{Cell as Shared, RefCell};
use std::sync::Arc;

use rivet_compiler::settings::{ENVELOPE, OPERATOR};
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
use super::msg::{Action, Part, Shape};
use super::surface::{Surface, surface};
use super::waves::Harmonics;
use super::{Look, SoundMsg};
use crate::model::{Fm, Instrument, Wave};

/// The height of a row of settings, in dips.
pub(super) const FIELDS: f32 = 38.0;
/// How far a notch of the wheel scrolls.
const NOTCH: Dip = Dip(48.0);

/// The height of the buttons.
const BUTTON: f32 = 28.0;
const PARTS: [Part; 2] = [Part::Fm, Part::Wave];

const SHAPES: [(&str, Shape); 5] = [
    ("Sine", Shape::Sine),
    ("Saw", Shape::Saw),
    ("Square", Shape::Square),
    ("Triangle", Shape::Triangle),
    ("Organ", Shape::Organ),
];

/// The panel.
pub(super) struct InstrumentView<M: 'static> {
    scroll: Handle<ScrollView<M>>,
    title: Handle<Label<M>>,
    copy: Handle<Surface<M, Buttons>>,
    manner: Handle<Surface<M, Fields>>,
    /// The buttons that add a part or take it out.
    parts: [Handle<Surface<M, Buttons>>; 2],
    fm_fields: Handle<Surface<M, Fields>>,
    algorithms: Handle<Surface<M, Algorithms>>,
    operators: Handle<Surface<M, Envelopes>>,
    operator: Handle<Surface<M, Fields>>,
    more: Handle<Surface<M, Fields>>,
    wave_fields: Handle<Surface<M, Fields>>,
    harmonics: Handle<Surface<M, Harmonics>>,
    /// The shapes, and the buttons that add a wave or take it out.
    drawing: [Handle<Surface<M, Buttons>>; 2],
    envelope: Handle<Surface<M, Envelopes>>,
    envelope_fields: Handle<Surface<M, Fields>>,
    shown: RefCell<Option<Arc<Instrument>>>,
    /// The operator and the wave whose settings are shown.
    at: (Shared<usize>, Shared<usize>),
}

impl<M: 'static> Default for InstrumentView<M> {
    fn default() -> InstrumentView<M> {
        InstrumentView {
            scroll: Handle::new(),
            title: Handle::new(),
            copy: Handle::new(),
            manner: Handle::new(),
            parts: [Handle::new(), Handle::new()],
            fm_fields: Handle::new(),
            algorithms: Handle::new(),
            operators: Handle::new(),
            operator: Handle::new(),
            more: Handle::new(),
            wave_fields: Handle::new(),
            harmonics: Handle::new(),
            drawing: [Handle::new(), Handle::new()],
            envelope: Handle::new(),
            envelope_fields: Handle::new(),
            shown: RefCell::new(None),
            at: (Shared::new(0), Shared::new(0)),
        }
    }
}

impl<M: Clone + 'static> InstrumentView<M> {
    pub fn layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> ScrollBuild<M> {
        let head = |title: &str, button: &Handle<Surface<M, Buttons>>| {
            row().gap(8).children((
                label(title).caption().fill(1),
                surface(button, map.clone()).width(80),
            ))
        };
        let title = row().gap(8).children((
            label("").bind(&self.title).fill(1),
            surface(&self.copy, map.clone()).width(160),
        ));
        let [fm, wave] = &self.parts;
        // Without panels inside: measuring those takes twice as long with each
        // that is in another.
        let all = column().padding(6).gap(6).children((
            title.height(BUTTON),
            surface(&self.manner, map.clone()).height(FIELDS),
            head("Mega Drive: FM", fm).height(BUTTON),
            self.fm_layout(map.clone()),
            head("PC and Super Nintendo: waves", wave).height(BUTTON),
            self.wave_layout(map),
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

    fn wave_layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Layout<M> {
        let [shapes, waves] = &self.drawing;
        column().gap(6).children((
            surface(&self.wave_fields, map.clone()).height(FIELDS),
            surface(&self.harmonics, map.clone()).height(120),
            surface(shapes, map.clone()).height(BUTTON),
            surface(waves, map.clone()).height(BUTTON),
            surface(&self.envelope, map.clone()).height(72),
            surface(&self.envelope_fields, map.clone()).height(FIELDS),
        ))
    }

    /// The node of the panel.
    pub fn id(&self) -> WidgetId {
        self.scroll.get().id()
    }

    /// Hides what the instrument does not have, or what cannot be done with it.
    fn show_parts(&self, ui: &Ui<M>, instrument: &Instrument) {
        let fm = instrument.fm.as_ref().map(|fm| fm.noise.on);
        let wave = instrument.wave.as_ref().map(|wave| wave.noise.on);
        // An instrument needs one of its parts.
        let one = fm.is_some() != wave.is_some();
        for ((button, there), part) in (self.parts.iter().zip([fm, wave])).zip(PARTS) {
            let button = button.get();
            let text = if there.is_some() { "Remove" } else { "Add" };
            button.with(|face| face.show(vec![(text, Action::Part(part))]));
            let can = !instrument.builtin && !(one && there.is_some());
            ui.set_visible(button.id(), can);
        }
        let copy = vec![("Make my own copy", Action::Copy)];
        self.copy.get().with(|face| face.show(copy));
        let shapes = SHAPES.map(|(name, shape)| (name, Action::Shape(shape)));
        let waves = [
            ("Add a wave", Action::AddWave),
            ("Remove this wave", Action::RemoveWave),
        ];
        for (buttons, all) in self.drawing.iter().zip([shapes.to_vec(), waves.to_vec()]) {
            buttons.get().with(|face| face.show(all));
        }
        ui.set_visible(self.copy.get().id(), instrument.builtin);
        ui.set_visible(self.fm_fields.get().id(), fm.is_some());
        let tone = fm == Some(false);
        ui.set_visible(self.algorithms.get().id(), tone);
        ui.set_visible(self.operators.get().id(), tone);
        ui.set_visible(self.operator.get().id(), tone);
        ui.set_visible(self.more.get().id(), tone);
        ui.set_visible(self.wave_fields.get().id(), wave.is_some());
        ui.set_visible(self.envelope.get().id(), wave.is_some());
        ui.set_visible(self.envelope_fields.get().id(), wave.is_some());
        let tone = wave == Some(false);
        ui.set_visible(self.harmonics.get().id(), tone);
        for button in &self.drawing {
            ui.set_visible(button.get().id(), tone && !instrument.builtin);
        }
    }

    pub fn show(&self, ui: &Ui<M>, instrument: &Arc<Instrument>) {
        let old = self.shown.replace(Some(instrument.clone()));
        if old.as_ref() == Some(instrument) {
            return;
        }
        if old.is_none_or(|old| old.name != instrument.name) {
            self.at.0.set(0);
            self.at.1.set(0);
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
            true => format!("{} comes with the language", instrument.name),
            false => instrument.name.clone(),
        });
        self.show_parts(ui, &instrument);
        let cells = cells::manner(&instrument);
        self.manner.get().with(|fields| fields.show(cells, fixed));
        if let Some(fm) = &instrument.fm {
            self.show_fm(fm, fixed);
        }
        if let Some(wave) = &instrument.wave {
            self.show_wave(wave, fixed);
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
                fm: true,
                heard: heard >> at & 1 == 1,
            });
        let at = self.at.0.get().min(fm.operators.len().saturating_sub(1));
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

    fn show_wave(&self, wave: &Wave, fixed: bool) {
        let cells = cells::wave(wave);
        self.wave_fields
            .get()
            .with(|fields| fields.show(cells, fixed));
        let at = self.at.1.get().min(wave.waves.len().saturating_sub(1));
        self.at.1.set(at);
        self.harmonics
            .get()
            .with(|face| face.show(&wave.place, &wave.waves, at, fixed));
        let shape = Envelope {
            title: "Envelope".to_owned(),
            place: wave.place.clone(),
            fields: ENVELOPE,
            values: wave.envelope.clone(),
            fm: false,
            heard: true,
        };
        self.envelope
            .get()
            .with(|face| face.show(vec![shape], 0, fixed));
        let cells = cells::envelope(wave);
        self.envelope_fields
            .get()
            .with(|fields| fields.show(cells, fixed));
    }

    /// Shows another operator or wave, or what is further down.
    pub fn look(&self, ui: &Ui<M>, look: Look) {
        match look {
            Look::Operator(at) => self.at.0.set(at),
            Look::Wave(at) => self.at.1.set(at),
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

    /// The wave that is shown.
    pub fn wave(&self) -> usize {
        self.at.1.get()
    }
}
