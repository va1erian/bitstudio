//! The panel of the light, the fog and what else is the same everywhere in a level.

use std::rc::Rc;

use rivet_space::level::{Light, MAX_SIGHT, PARTS, Place, Setting, SettingKind};
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, checkbox, column, edit, label, row, separator,
};
use xui_core::backend::WidgetId;
use xui_core::widget::{CheckBox, Edit, HasText};

use super::layout::Lift;
use super::numbers::Number;
use super::state::State;
use super::view::{LevelMsg, LevelView};
use crate::level::{angles, direction, place, spot};
use crate::widgets::{color, find, hex};

/// The light that a level gets which had none.
const LIGHT: Light = Light {
    way: [500, -800, 500],
    color: [0xFF; 3],
    shade: [0x60, 0x60, 0x80],
};

/// Where fog begins and ends in a level which had none, in units.
const FOG: [i32; 2] = [10 * PARTS, 40 * PARTS];

/// What the panel asks for. The fields are read when the message is acted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingMsg {
    /// Have light from one side, or only colours as they are.
    HasLight(bool),
    /// Let it shine as the two fields say.
    Way,
    /// Take the colours of the light and of the shade.
    LightColors,
    /// Have fog, or see as far as the machine can.
    HasFog(bool),
    /// Let the fog begin and end where the fields say.
    Fog,
    /// Take the colour that is behind everything.
    Backdrop,
    /// Let things live so far around the camera.
    Near,
}

/// The widgets.
pub(super) struct Settings<M: 'static> {
    has_light: Handle<CheckBox<M>>,
    /// To the right and down.
    way: [Number<M>; 2],
    light: Handle<Edit<M>>,
    shade: Handle<Edit<M>>,
    has_fog: Handle<CheckBox<M>>,
    fog: [Number<M>; 2],
    backdrop: Handle<Edit<M>>,
    near: Number<M>,
}

impl<M: 'static> Default for Settings<M> {
    fn default() -> Settings<M> {
        let number = |msg| Number::new(LevelMsg::Setting(msg));
        Settings {
            has_light: Handle::new(),
            way: [number(SettingMsg::Way), number(SettingMsg::Way)],
            light: Handle::new(),
            shade: Handle::new(),
            has_fog: Handle::new(),
            fog: [number(SettingMsg::Fog), number(SettingMsg::Fog)],
            backdrop: Handle::new(),
            near: number(SettingMsg::Near),
        }
    }
}

/// The panel.
pub(super) fn settings_panel<M: 'static>(fields: &Settings<M>, lift: &Lift<M>) -> Layout<M> {
    let far = f64::from(MAX_SIGHT / PARTS);
    let tick = |text: &str, msg: fn(bool) -> SettingMsg| {
        let lift = Rc::clone(lift);
        checkbox(text).on_toggle(move |on| lift(LevelMsg::Setting(msg(on))))
    };
    let named = |name: &str| row().gap(4).align(Align::Center).child(label(name).fill(1));
    let number = |name: &str, field: &Number<M>, range, step| {
        named(name).child(field.layout(lift, range, step).width(100))
    };
    let color = |name: &str, field: &Handle<Edit<M>>, msg| {
        let lift = Rc::clone(lift);
        let edit = edit().on_change(move |_| lift(LevelMsg::Setting(msg)));
        named(name).child(edit.bind(field).width(100))
    };
    let [right, down] = &fields.way;
    let [from, to] = &fields.fog;
    column()
        .padding(8)
        .gap(6)
        .child(tick("Light from one side", SettingMsg::HasLight).bind(&fields.has_light))
        .child(number(
            "Direction, in degrees",
            right,
            [-180.0, 360.0],
            15.0,
        ))
        .child(number("Steepness, in degrees", down, [-90.0, 90.0], 5.0))
        .child(color("Colour", &fields.light, SettingMsg::LightColors))
        .child(color(
            "In the shade",
            &fields.shade,
            SettingMsg::LightColors,
        ))
        .child(separator())
        .child(tick("Fog", SettingMsg::HasFog).bind(&fields.has_fog))
        .child(number("Begins at", from, [0.0, far], 1.0))
        .child(number("Hides all at", to, [0.0, far], 1.0))
        .child(separator())
        .child(color("Backdrop", &fields.backdrop, SettingMsg::Backdrop))
        .child(number("Things live around", &fields.near, [1.0, far], 1.0))
}

impl<M: 'static> Settings<M> {
    /// The fields for numbers.
    pub(super) fn numbers(&self) -> impl Iterator<Item = &Number<M>> {
        self.way.iter().chain(&self.fog).chain([&self.near])
    }

    /// Whether a field for letters has the keyboard, which `holder` has.
    pub(super) fn hold(&self, holder: WidgetId) -> bool {
        self.colors().iter().any(|field| field.1 == Some(holder))
    }

    /// The field with this number of those that send `msg`.
    pub(super) fn find(&self, msg: LevelMsg, number: usize) -> Option<WidgetId> {
        let LevelMsg::Setting(setting) = msg else {
            return None;
        };
        let colors = self.colors().into_iter();
        let mut colors = colors.filter(|(msg, _)| *msg == setting);
        let color = colors.nth(number).and_then(|(_, field)| field);
        color.or_else(|| find(self.numbers(), msg, number))
    }

    /// The fields for colours, and what each sends.
    fn colors(&self) -> [(SettingMsg, Option<WidgetId>); 3] {
        let id = |field: &Handle<Edit<M>>| Some(field.try_get()?.id());
        [
            (SettingMsg::LightColors, id(&self.light)),
            (SettingMsg::LightColors, id(&self.shade)),
            (SettingMsg::Backdrop, id(&self.backdrop)),
        ]
    }

    /// The way of the light if another was written, which goes `way` until now. An angle that
    /// nobody wrote keeps the digits that its field does not show.
    fn way(&self, way: Place) -> Option<Place> {
        if !self.way.iter().any(Number::is_new) {
            return None;
        }
        let [right, down] = angles(spot(way));
        let angle = |field: &Number<M>, old| match field.is_new() {
            true => field.value(),
            false => Some(old),
        };
        let written = [angle(&self.way[0], right)?, angle(&self.way[1], down)?];
        Some(place(direction(written)))
    }

    fn fog(&self) -> Option<[i32; 2]> {
        let [from, to] = &self.fog;
        Some([from.parts()?, to.parts()?])
    }
}

fn typed(field: &Handle<Edit<impl Sized + 'static>>) -> Result<[u8; 3], String> {
    let text = field.try_get().map(|field| field.text());
    color(&text.unwrap_or_default()).ok_or_else(|| "A colour is like #ffcc00".to_owned())
}

/// The degrees that a field shows.
fn shown(degrees: f64) -> f64 {
    (degrees * 10.0).round() / 10.0
}

impl<M: 'static> LevelView<M> {
    /// Acts on a message of the panel.
    pub(super) fn setting_message(&self, state: &mut State, msg: SettingMsg) {
        let fields = &self.handles.settings;
        let light = state.level().light();
        let mut set = |setting: Setting| {
            let run = format!("{:?}", setting.kind());
            let change = |level: &mut rivet_space::Level| level.set(setting);
            state.editor.document.change(Some(&run), change);
        };
        let mut unset = None;
        // What is typed letter by letter must stay as it is typed.
        let mut is_typed = false;
        let mut wrong = None;
        match msg {
            SettingMsg::HasLight(true) => set(Setting::Light(light.unwrap_or(LIGHT))),
            SettingMsg::HasLight(false) => unset = Some(SettingKind::Light),
            SettingMsg::Way => {
                if let Some(light) = light
                    && let Some(way) = fields.way(light.way)
                {
                    set(Setting::Light(Light { way, ..light }));
                }
            }
            SettingMsg::LightColors => {
                is_typed = true;
                match (typed(&fields.light), typed(&fields.shade), light) {
                    (Ok(color), Ok(shade), Some(Light { way, .. })) => {
                        set(Setting::Light(Light { way, color, shade }));
                    }
                    (Err(what), ..) | (_, Err(what), _) => wrong = Some(what),
                    (.., None) => {}
                }
            }
            SettingMsg::HasFog(true) => set(Setting::Fog(FOG)),
            SettingMsg::HasFog(false) => unset = Some(SettingKind::Fog),
            SettingMsg::Fog => {
                if let Some([from, to]) = fields.fog() {
                    set(Setting::Fog([from, to.max(from)]));
                }
            }
            SettingMsg::Backdrop => {
                is_typed = true;
                match typed(&fields.backdrop) {
                    Ok(color) => set(Setting::Backdrop(color)),
                    Err(what) => wrong = Some(what),
                }
            }
            SettingMsg::Near => {
                if fields.near.is_new()
                    && let Some(near) = fields.near.parts()
                {
                    set(Setting::Near(near));
                }
            }
        }
        if let Some(kind) = unset {
            let document = &mut state.editor.document;
            document.change(None, |level| level.unset(kind));
        }
        state.message = wrong;
        if is_typed {
            state.revision += 1;
        } else {
            state.touch();
        }
    }

    /// Shows the settings of the level.
    pub(super) fn show_settings(&self, ui: &xui_core::app::Ui<M>, state: &State) {
        let fields = &self.handles.settings;
        let level = state.level();
        let light = level.light();
        let has_fog = level.fog() != [MAX_SIGHT; 2];
        for (field, on) in [
            (&fields.has_light, light.is_some()),
            (&fields.has_fog, has_fog),
        ] {
            if let Some(field) = field.try_get() {
                CheckBox::set_checked(&field, on);
            }
        }
        let known = light.unwrap_or(LIGHT);
        for (number, angle) in fields.way.iter().zip(angles(spot(known.way))) {
            number.show(shown(angle));
        }
        for (number, far) in fields.fog.iter().zip(level.fog()) {
            number.show_parts(far);
        }
        fields.near.show_parts(level.near());
        for (field, color) in [
            (&fields.light, known.color),
            (&fields.shade, known.shade),
            (&fields.backdrop, level.backdrop()),
        ] {
            if let Some(field) = field.try_get() {
                field.set_text(&hex(color));
            }
        }
        let numbers = |some: &[Number<M>; 2]| some.each_ref().map(Number::id);
        let edits = [&fields.light, &fields.shade].map(|field| Some(field.try_get()?.id()));
        let of_light = numbers(&fields.way).into_iter().chain(edits);
        for id in of_light.flatten() {
            ui.set_enabled(id, light.is_some());
        }
        for id in numbers(&fields.fog).into_iter().flatten() {
            ui.set_enabled(id, has_fog);
        }
    }
}
