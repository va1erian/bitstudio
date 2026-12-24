//! Buttons in a row. Those of the toolkit are passed over by the Tab key; these
//! are one stop, with the arrows to go from one to the next.

use xui_core::backend::{Event, TextAlign};
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::SoundMsg;
use super::msg::Action;
use super::surface::{Area, Face, Frame, Reply, inside};

/// The space between them, in dips.
const GAP: f32 = 4.0;

#[derive(Default)]
pub(super) struct Buttons {
    all: Vec<(&'static str, Action)>,
    /// The one that the keyboard uses.
    at: usize,
}

impl Buttons {
    pub fn show(&mut self, all: Vec<(&'static str, Action)>) {
        self.at = self.at.min(all.len().saturating_sub(1));
        self.all = all;
    }

    fn place(&self, at: usize, area: Area) -> Rect {
        let count = self.all.len().max(1) as i32;
        let edge = |at: i32| (area.width + area.px(GAP)) * at / count;
        let at = at as i32;
        Rect::new(edge(at), 0, edge(at + 1) - area.px(GAP), area.height)
    }

    fn press(&self) -> Reply {
        match self.all.get(self.at) {
            Some((_, action)) => Reply::say(SoundMsg::Do(*action)),
            None => Reply::none(),
        }
    }
}

impl Face for Buttons {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        for (at, (text, action)) in self.all.iter().enumerate() {
            let place = self.place(at, frame.area);
            // The way out of a panel in which nothing else can be changed.
            let main = *action == Action::Copy;
            frame.round(place, if main { theme.accent } else { theme.surface });
            let current = frame.focused && at == self.at;
            frame.outline(
                place,
                if current {
                    theme.border_focused
                } else {
                    theme.border
                },
            );
            let mut style = frame.small(if main {
                theme.text_on_accent
            } else {
                theme.text
            });
            style.align = TextAlign::Center;
            frame.text(text, place, &style);
        }
    }

    fn handle(&mut self, event: &Event, area: Area) -> Reply {
        match *event {
            Event::MouseDown {
                x,
                y,
                button: MouseButton::Left,
                ..
            } => {
                let under = (0..self.all.len()).find(|at| inside(self.place(*at, area), x, y));
                let Some(at) = under else {
                    return Reply::none();
                };
                self.at = at;
                self.press()
            }
            Event::KeyDown {
                key,
                repeat,
                system: false,
                ..
            } => match key {
                Key::LEFT => {
                    self.at = self.at.saturating_sub(1);
                    Reply::redraw()
                }
                Key::RIGHT => {
                    self.at = (self.at + 1).min(self.all.len().saturating_sub(1));
                    Reply::redraw()
                }
                Key::RETURN | Key::SPACE if repeat <= 1 => self.press(),
                _ => Reply::none(),
            },
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xui_core::message::Modifiers;

    #[test]
    fn a_button_is_pressed_with_the_mouse_or_the_keyboard() {
        let area = Area {
            width: 200,
            height: 28,
            dpi: 96,
        };
        let mut buttons = Buttons::default();
        let actions = [Action::Copy, Action::Delete];
        buttons.show(vec![("Copy", actions[0]), ("Delete", actions[1])]);
        let mut key = |key| {
            let event = Event::KeyDown {
                key,
                modifiers: Modifiers::NONE,
                repeat: 1,
                system: false,
            };
            buttons.handle(&event, area).say
        };
        assert_eq!(key(Key::RETURN), Some(SoundMsg::Do(actions[0])));
        assert_eq!(key(Key::RIGHT), None);
        assert_eq!(key(Key::SPACE), Some(SoundMsg::Do(actions[1])));
        let press = Event::MouseDown {
            x: 20,
            y: 10,
            button: MouseButton::Left,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(
            buttons.handle(&press, area).say,
            Some(SoundMsg::Do(actions[0]))
        );
        buttons.show(Vec::new());
        assert_eq!(buttons.handle(&press, area).say, None);
    }
}
