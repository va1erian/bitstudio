//! The keys of a page as pads.

use rivet_machine::Pad;
use rivet_machine::keys::{self, Key};

/// Which keys are down.
#[derive(Default)]
pub(crate) struct Keyboard {
    held: Vec<Key>,
    /// The keys pressed since the last step, so that a tap shorter than a
    /// frame is not lost.
    tapped: Vec<Key>,
}

impl Keyboard {
    /// Takes a key by its `KeyboardEvent.code` and says whether it is ours.
    pub(crate) fn set(&mut self, code: &str, down: bool) -> bool {
        let Some(key) = named(code) else {
            return false;
        };
        let known = self.held.contains(&key);
        if down && !known {
            self.held.push(key);
            self.tapped.push(key);
        } else if !down {
            self.held.retain(|held| *held != key);
        }
        true
    }

    /// The pads for one step.
    pub(crate) fn pads(&mut self) -> [Pad; 2] {
        let tapped = std::mem::take(&mut self.tapped);
        keys::pads(|key| self.held.contains(&key) || tapped.contains(&key))
    }
}

/// The names are those of the UI Events specification: they say where a key
/// is, whatever is printed on it.
fn named(code: &str) -> Option<Key> {
    Some(match code {
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "ArrowLeft" => Key::Left,
        "ArrowRight" => Key::Right,
        "KeyZ" => Key::Z,
        "KeyX" => Key::X,
        "KeyC" => Key::C,
        "Enter" => Key::Enter,
        "KeyV" => Key::V,
        "KeyQ" => Key::Q,
        "KeyE" => Key::E,
        "Backspace" => Key::Backspace,
        "KeyW" => Key::W,
        "KeyS" => Key::S,
        "KeyA" => Key::A,
        "KeyD" => Key::D,
        "Digit1" => Key::Digit1,
        "Digit2" => Key::Digit2,
        "Digit3" => Key::Digit3,
        "Digit4" => Key::Digit4,
        "Digit5" => Key::Digit5,
        "Digit6" => Key::Digit6,
        "Digit7" => Key::Digit7,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_machine::Button;

    #[test]
    fn a_short_tap_lasts_one_step() {
        let mut keyboard = Keyboard::default();
        assert!(keyboard.set("KeyZ", true));
        assert!(keyboard.set("KeyZ", false));
        assert!(keyboard.pads()[0].held(Button::A));
        assert_eq!(keyboard.pads(), [Pad::default(); 2]);
    }

    #[test]
    fn held_keys_repeat_without_new_taps() {
        let mut keyboard = Keyboard::default();
        for _ in 0..3 {
            keyboard.set("ArrowLeft", true);
            assert!(keyboard.pads()[0].held(Button::Left));
        }
        keyboard.set("ArrowLeft", false);
        assert_eq!(keyboard.pads(), [Pad::default(); 2]);
        assert!(!keyboard.set("Escape", true));
    }
}
