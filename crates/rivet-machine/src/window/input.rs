//! What the keyboard says to the pads, one step at a time, and to the window.

use crate::Pad;
use crate::keys::Key;
use winit::keyboard::KeyCode;

/// What a key asks of the player itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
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
    held: Vec<Key>,
    /// Pressed since the last step, so that a press and release within one
    /// frame is not lost.
    tapped: Vec<Key>,
}

impl Keyboard {
    /// Notes `stroke` and returns what it asks of the player. Only a fresh
    /// press counts as one: neither repeats nor keys that were already down
    /// when the window got the focus.
    pub(super) fn stroke(&mut self, stroke: Stroke) -> Option<Command> {
        let key = pad_key(stroke.code);
        if !stroke.pressed {
            self.held.retain(|held| Some(*held) != key);
            return None;
        }
        if stroke.repeat || stroke.synthetic {
            return None;
        }
        if let Some(key) = key {
            self.held.push(key);
            self.tapped.push(key);
        }
        command(stroke.code)
    }

    /// Lets go of every key: the window will not hear of their release.
    pub(super) fn unfocus(&mut self) {
        self.held.clear();
        self.tapped.clear();
    }

    /// The pads for one step.
    pub(super) fn pads(&mut self) -> [Pad; 2] {
        let pads = crate::keys::pads(|key| self.held.contains(&key) || self.tapped.contains(&key));
        self.tapped.clear();
        pads
    }
}

fn command(code: KeyCode) -> Option<Command> {
    match code {
        KeyCode::Escape => Some(Command::Quit),
        KeyCode::F5 => Some(Command::Reset),
        KeyCode::F2 => Some(Command::ToggleCrt),
        KeyCode::F3 => Some(Command::ToggleWhole),
        KeyCode::F11 => Some(Command::ToggleFullscreen),
        _ => None,
    }
}

/// The pad key at the place of `code`.
fn pad_key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::KeyZ => Key::Z,
        KeyCode::KeyX => Key::X,
        KeyCode::KeyC => Key::C,
        KeyCode::Enter => Key::Enter,
        KeyCode::KeyV => Key::V,
        KeyCode::KeyQ => Key::Q,
        KeyCode::KeyE => Key::E,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::KeyW => Key::W,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyD => Key::D,
        KeyCode::Digit1 => Key::Digit1,
        KeyCode::Digit2 => Key::Digit2,
        KeyCode::Digit3 => Key::Digit3,
        KeyCode::Digit4 => Key::Digit4,
        KeyCode::Digit5 => Key::Digit5,
        KeyCode::Digit6 => Key::Digit6,
        KeyCode::Digit7 => Key::Digit7,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;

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
        assert!(keyboard.pads()[0].held(Button::A));
        assert_eq!(keyboard.pads(), [Pad::default(); 2]);
    }

    #[test]
    fn keys_do_not_stick_when_the_focus_leaves() {
        let mut keyboard = Keyboard::default();
        keyboard.stroke(down(KeyCode::ArrowLeft));
        assert!(keyboard.pads()[0].held(Button::Left));
        assert!(keyboard.pads()[0].held(Button::Left));
        keyboard.unfocus();
        assert_eq!(keyboard.pads(), [Pad::default(); 2]);
        // Still down on return: it counts again only once pressed anew.
        keyboard.stroke(Stroke {
            synthetic: true,
            ..down(KeyCode::ArrowLeft)
        });
        keyboard.stroke(Stroke {
            repeat: true,
            ..down(KeyCode::ArrowLeft)
        });
        assert_eq!(keyboard.pads(), [Pad::default(); 2]);
        keyboard.stroke(down(KeyCode::ArrowLeft));
        assert!(keyboard.pads()[0].held(Button::Left));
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
}
