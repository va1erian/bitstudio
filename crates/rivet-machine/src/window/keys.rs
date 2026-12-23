//! Which keys are which buttons.

use crate::{Button, Pad};
use minifb::Key;

/// `(key, player index, button)`.
const BINDINGS: [(Key, usize, Button); 15] = [
    (Key::Up, 0, Button::Up),
    (Key::Down, 0, Button::Down),
    (Key::Left, 0, Button::Left),
    (Key::Right, 0, Button::Right),
    (Key::Z, 0, Button::A),
    (Key::X, 0, Button::B),
    (Key::C, 0, Button::C),
    (Key::Enter, 0, Button::Start),
    (Key::W, 1, Button::Up),
    (Key::S, 1, Button::Down),
    (Key::A, 1, Button::Left),
    (Key::D, 1, Button::Right),
    (Key::Key1, 1, Button::A),
    (Key::Key2, 1, Button::B),
    (Key::Key3, 1, Button::C),
];

/// The pads while the keys `is_down` accepts are held.
pub(super) fn pads(is_down: impl Fn(Key) -> bool) -> [Pad; 2] {
    let mut pads = [Pad::default(); 2];
    for (key, player, button) in BINDINGS {
        if is_down(key) {
            pads[player].set(button, true);
        }
    }
    pads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_player_has_their_own_keys() {
        let [one, two] = pads(|key| matches!(key, Key::Up | Key::Z | Key::A | Key::Key3));
        assert_eq!(one, Pad(Button::Up as u16 | Button::A as u16));
        assert_eq!(two, Pad(Button::Left as u16 | Button::C as u16));
    }

    #[test]
    fn unbound_keys_do_nothing() {
        assert_eq!(pads(|key| key == Key::Q), [Pad::default(); 2]);
    }
}
