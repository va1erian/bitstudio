//! The two ways to show a source file.

use super::super::msg::Msg;
use bitstudio_sound::SoundView;
use xui::Ui;
use xui::arrange::{Align, Handle, Layout, LayoutExt, column, panel, row, stack, toggle_button};
use xui::widget::{Panel, ToggleButton};

/// The two faces of a source file, and the buttons that choose one.
#[derive(Default)]
pub(crate) struct Faces {
    text_button: Handle<ToggleButton<Msg>>,
    sound_button: Handle<ToggleButton<Msg>>,
    text: Handle<Panel<Msg>>,
    sound: Handle<Panel<Msg>>,
    pub(super) view: SoundView<Msg>,
    /// Whether the Sound face is shown.
    open: bool,
}

impl Faces {
    /// The faces, with `editor` as the text.
    pub(crate) fn layout(&self, editor: Layout<Msg>) -> Layout<Msg> {
        let face = |title: &str, sound| toggle_button(title).on_toggle(move |_| Msg::Face(sound));
        let buttons = row().padding(4).gap(4).align(Align::Center).children((
            face("Code", false).bind(&self.text_button).width(64),
            face("Sound", true).bind(&self.sound_button).width(64),
        ));
        let sound = self.view.layout(Msg::Sound);
        column().children((
            buttons,
            stack()
                .children((
                    panel(editor).plain().bind(&self.text).fill(1),
                    panel(sound).plain().bind(&self.sound).fill(1),
                ))
                .fill(1),
        ))
    }

    /// Whether the Sound face is shown.
    pub(crate) fn open(&self) -> bool {
        self.open
    }

    pub(super) fn turn(&mut self, sound: bool, ui: &Ui<Msg>) {
        self.open = sound;
        self.text_button.get().set_checked(!sound);
        self.sound_button.get().set_checked(sound);
        ui.set_visible(self.text.get().id(), !sound);
        ui.set_visible(self.sound.get().id(), sound);
    }

    /// Gives the keyboard to the Sound face.
    pub(crate) fn focus(&self, ui: &Ui<Msg>) {
        self.view.focus(ui);
    }
}
