//! Which key is which button, as the player wants it.

use crate::keys::{self, Key};
use crate::{Button, Pad};
use winit::keyboard::KeyCode;

/// One key, or none, for each button of both players.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Bindings {
    keys: [[Option<KeyCode>; Button::ALL.len()]; 2],
}

impl Default for Bindings {
    /// Those of [`keys::BINDINGS`].
    fn default() -> Bindings {
        let mut bindings = Bindings {
            keys: Default::default(),
        };
        for (key, player, button) in keys::BINDINGS {
            bindings.set(player, button, Some(code(key)));
        }
        bindings
    }
}

impl Bindings {
    pub(super) fn key(&self, player: usize, button: Button) -> Option<KeyCode> {
        self.keys[player][place(button)]
    }

    /// Puts `key` on a button, whatever else it is on.
    pub(super) fn set(&mut self, player: usize, button: Button, key: Option<KeyCode>) {
        self.keys[player][place(button)] = key;
    }

    /// Gives `key` to a button. The button that had it gets the key that this one
    /// had, so that no key does two things.
    pub(super) fn bind(&mut self, player: usize, button: Button, key: KeyCode) {
        let old = self.key(player, button);
        for slot in self.keys.iter_mut().flatten() {
            if *slot == Some(key) {
                *slot = old;
            }
        }
        self.set(player, button, Some(key));
    }

    /// The pads while the keys `is_down` accepts are held.
    pub(super) fn pads(&self, is_down: impl Fn(KeyCode) -> bool) -> [Pad; 2] {
        [0, 1].map(|player| {
            let mut pad = Pad::default();
            for button in Button::ALL {
                pad.set(button, self.key(player, button).is_some_and(&is_down));
            }
            pad
        })
    }
}

/// Where a button is in [`Button::ALL`]: each is one bit, in that order.
fn place(button: Button) -> usize {
    (button as u16).trailing_zeros() as usize
}

/// The place of `key` on the keyboard.
fn code(key: Key) -> KeyCode {
    match key {
        Key::Up => KeyCode::ArrowUp,
        Key::Down => KeyCode::ArrowDown,
        Key::Left => KeyCode::ArrowLeft,
        Key::Right => KeyCode::ArrowRight,
        Key::Z => KeyCode::KeyZ,
        Key::X => KeyCode::KeyX,
        Key::C => KeyCode::KeyC,
        Key::Enter => KeyCode::Enter,
        Key::V => KeyCode::KeyV,
        Key::Q => KeyCode::KeyQ,
        Key::E => KeyCode::KeyE,
        Key::Backspace => KeyCode::Backspace,
        Key::W => KeyCode::KeyW,
        Key::S => KeyCode::KeyS,
        Key::A => KeyCode::KeyA,
        Key::D => KeyCode::KeyD,
        Key::Digit1 => KeyCode::Digit1,
        Key::Digit2 => KeyCode::Digit2,
        Key::Digit3 => KeyCode::Digit3,
        Key::Digit4 => KeyCode::Digit4,
        Key::Digit5 => KeyCode::Digit5,
        Key::Digit6 => KeyCode::Digit6,
        Key::Digit7 => KeyCode::Digit7,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_a_place_of_its_own() {
        for (index, button) in Button::ALL.into_iter().enumerate() {
            assert_eq!(place(button), index);
        }
    }

    #[test]
    fn a_key_that_is_taken_changes_places() {
        let mut bindings = Bindings::default();
        bindings.bind(0, Button::A, KeyCode::KeyW);
        assert_eq!(bindings.key(0, Button::A), Some(KeyCode::KeyW));
        assert_eq!(bindings.key(1, Button::Up), Some(KeyCode::KeyZ));
        let [one, two] = bindings.pads(|key| key == KeyCode::KeyW);
        assert_eq!((one, two), (Pad(Button::A as u16), Pad::default()));
        // The same key again changes nothing.
        let before = bindings.clone();
        bindings.bind(0, Button::A, KeyCode::KeyW);
        assert_eq!(bindings, before);
    }
}
