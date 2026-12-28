//! What the keyboard says to the pads, one step at a time, and to the window.

use super::bindings::Bindings;
use crate::{Button, Pad};
use winit::keyboard::KeyCode;

/// What a key asks of the player itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    OpenMenu,
    Quit,
    Reset,
    ToggleCrt,
    ToggleWhole,
    ToggleFullscreen,
}

/// One key going down or up, as the window reports it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub(super) code: KeyCode,
    pub(super) pressed: bool,
    /// Sent again by the system because the key is being held.
    pub(super) repeat: bool,
    /// Made up by the window system when the focus moves, for a key that was
    /// already down.
    pub(super) synthetic: bool,
}

/// Turns held and tapped keys into pads.
#[derive(Default)]
pub(super) struct Keyboard {
    held: Vec<KeyCode>,
    /// Pressed since the last step, so that a press and release within one
    /// frame is not lost.
    tapped: Vec<KeyCode>,
}

impl Keyboard {
    /// Notes `stroke` and returns what it asks of the player. Only a fresh
    /// press counts as one: neither repeats nor keys that were already down
    /// when the window got the focus.
    pub(super) fn stroke(&mut self, stroke: Stroke) -> Option<Command> {
        if !stroke.pressed {
            self.held.retain(|held| *held != stroke.code);
            return None;
        }
        if stroke.repeat || stroke.synthetic {
            return None;
        }
        self.held.push(stroke.code);
        self.tapped.push(stroke.code);
        command(stroke.code)
    }

    /// Lets go of every key: the window will not hear of their release.
    pub(super) fn unfocus(&mut self) {
        self.held.clear();
        self.tapped.clear();
    }

    /// The pads for one step, by `bindings`. A `message` asks for Enter, which then
    /// is Start whatever the player made of it.
    pub(super) fn pads(&mut self, bindings: &Bindings, message: bool) -> [Pad; 2] {
        let is_down = |key| self.held.contains(&key) || self.tapped.contains(&key);
        let mut pads = bindings.pads(is_down);
        if message && is_down(KeyCode::Enter) {
            pads[0].set(Button::Start, true);
        }
        self.tapped.clear();
        pads
    }
}

fn command(code: KeyCode) -> Option<Command> {
    match code {
        KeyCode::F1 => Some(Command::OpenMenu),
        KeyCode::Escape => Some(Command::Quit),
        KeyCode::F5 => Some(Command::Reset),
        KeyCode::F2 => Some(Command::ToggleCrt),
        KeyCode::F3 => Some(Command::ToggleWhole),
        KeyCode::F11 => Some(Command::ToggleFullscreen),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pads(keyboard: &mut Keyboard) -> [Pad; 2] {
        keyboard.pads(&Bindings::default(), false)
    }

    fn down(code: KeyCode) -> Stroke {
        Stroke {
            code,
            pressed: true,
            repeat: false,
            synthetic: false,
        }
    }

    fn up(code: KeyCode) -> Stroke {
        Stroke {
            pressed: false,
            ..down(code)
        }
    }

    #[test]
    fn a_tap_between_two_steps_lasts_one_step() {
        let mut keyboard = Keyboard::default();
        keyboard.stroke(down(KeyCode::KeyZ));
        keyboard.stroke(up(KeyCode::KeyZ));
        assert!(pads(&mut keyboard)[0].held(Button::A));
        assert_eq!(pads(&mut keyboard), [Pad::default(); 2]);
    }

    #[test]
    fn keys_do_not_stick_when_the_focus_leaves() {
        let mut keyboard = Keyboard::default();
        keyboard.stroke(down(KeyCode::ArrowLeft));
        assert!(pads(&mut keyboard)[0].held(Button::Left));
        assert!(pads(&mut keyboard)[0].held(Button::Left));
        keyboard.unfocus();
        assert_eq!(pads(&mut keyboard), [Pad::default(); 2]);
        // Still down on return: it counts again only once pressed anew.
        keyboard.stroke(Stroke {
            synthetic: true,
            ..down(KeyCode::ArrowLeft)
        });
        keyboard.stroke(Stroke {
            repeat: true,
            ..down(KeyCode::ArrowLeft)
        });
        assert_eq!(pads(&mut keyboard), [Pad::default(); 2]);
        keyboard.stroke(down(KeyCode::ArrowLeft));
        assert!(pads(&mut keyboard)[0].held(Button::Left));
    }

    #[test]
    fn a_command_is_given_once_per_press() {
        let mut keyboard = Keyboard::default();
        let fullscreen = Some(Command::ToggleFullscreen);
        assert_eq!(keyboard.stroke(down(KeyCode::F11)), fullscreen);
        let repeat = Stroke {
            repeat: true,
            ..down(KeyCode::F11)
        };
        assert_eq!(keyboard.stroke(repeat), None);
        assert_eq!(keyboard.stroke(up(KeyCode::F11)), None);
        let synthetic = Stroke {
            synthetic: true,
            ..down(KeyCode::Escape)
        };
        assert_eq!(keyboard.stroke(synthetic), None);
        assert_eq!(keyboard.stroke(down(KeyCode::Escape)), Some(Command::Quit));
    }

    #[test]
    fn enter_answers_a_message_whatever_it_is_bound_to() {
        let mut bindings = Bindings::default();
        bindings.bind(0, Button::Start, KeyCode::Space);
        let mut keyboard = Keyboard::default();
        keyboard.stroke(down(KeyCode::Enter));
        assert!(!keyboard.pads(&bindings, false)[0].held(Button::Start));
        assert!(keyboard.pads(&bindings, true)[0].held(Button::Start));
    }
}
