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
    /// The letter V.
    V,
    /// The letter Q.
    Q,
    /// The letter E.
    E,
    /// Backspace.
    Backspace,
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
    /// The digit 4.
    Digit4,
    /// The digit 5.
    Digit5,
    /// The digit 6.
    Digit6,
    /// The digit 7.
    Digit7,
}

/// `(key, player index, button)`: player one on the arrows, Z/X/C/V, Q and E for the
/// shoulders, Enter and Backspace; player two on WASD, 1 to 4, 5 and 6 for the
/// shoulders, and 7 for select.
pub const BINDINGS: [(Key, usize, Button); 23] = [
    (Key::Up, 0, Button::Up),
    (Key::Down, 0, Button::Down),
    (Key::Left, 0, Button::Left),
    (Key::Right, 0, Button::Right),
    (Key::Z, 0, Button::A),
    (Key::X, 0, Button::B),
    (Key::C, 0, Button::C),
    (Key::Enter, 0, Button::Start),
    (Key::V, 0, Button::Y),
    (Key::Q, 0, Button::L),
    (Key::E, 0, Button::R),
    (Key::Backspace, 0, Button::Select),
    (Key::W, 1, Button::Up),
    (Key::S, 1, Button::Down),
    (Key::A, 1, Button::Left),
    (Key::D, 1, Button::Right),
    (Key::Digit1, 1, Button::A),
    (Key::Digit2, 1, Button::B),
    (Key::Digit3, 1, Button::C),
    (Key::Digit4, 1, Button::Y),
    (Key::Digit5, 1, Button::L),
    (Key::Digit6, 1, Button::R),
    (Key::Digit7, 1, Button::Select),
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
        assert_eq!(one, Pad(Button::Up as u32 | Button::A as u32));
        assert_eq!(two, Pad(Button::Left as u32 | Button::C as u32));
    }

    #[test]
    fn nothing_held_is_nothing_pressed() {
        assert_eq!(pads(|_| false), [Pad::default(); 2]);
    }
}
