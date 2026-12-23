//! Which keyboard keys are which pad buttons.
//!
//! Hosts name their own keys and translate them to [`Key`].

use crate::{Button, Pad};

/// A key that drives a pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// The letter Z.
    Z,
    /// The letter X.
    X,
    /// The letter C.
    C,
    /// Enter.
    Enter,
    /// The letter W.
    W,
    /// The letter S.
    S,
    /// The letter A.
    A,
    /// The letter D.
    D,
    /// The digit 1.
    Digit1,
    /// The digit 2.
    Digit2,
    /// The digit 3.
    Digit3,
}

/// `(key, player index, button)`: player one on the arrows, Z/X/C and Enter,
/// player two on WASD and 1/2/3.
pub const BINDINGS: [(Key, usize, Button); 15] = [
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
    (Key::Digit1, 1, Button::A),
    (Key::Digit2, 1, Button::B),
    (Key::Digit3, 1, Button::C),
];

/// The pads while the keys `is_down` accepts are held.
pub fn pads(is_down: impl Fn(Key) -> bool) -> [Pad; 2] {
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
        let [one, two] = pads(|key| matches!(key, Key::Up | Key::Z | Key::A | Key::Digit3));
        assert_eq!(one, Pad(Button::Up as u16 | Button::A as u16));
        assert_eq!(two, Pad(Button::Left as u16 | Button::C as u16));
    }

    #[test]
    fn nothing_held_is_nothing_pressed() {
        assert_eq!(pads(|_| false), [Pad::default(); 2]);
    }
}
