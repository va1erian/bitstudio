//! The window library's names for the keys that drive the pads.

use crate::Pad;
use crate::keys::Key;

/// The pads while the window keys `is_down` accepts are held.
pub(super) fn pads(is_down: impl Fn(minifb::Key) -> bool) -> [Pad; 2] {
    crate::keys::pads(|key| is_down(name(key)))
}

fn name(key: Key) -> minifb::Key {
    use minifb::Key as Window;
    match key {
        Key::Up => Window::Up,
        Key::Down => Window::Down,
        Key::Left => Window::Left,
        Key::Right => Window::Right,
        Key::Z => Window::Z,
        Key::X => Window::X,
        Key::C => Window::C,
        Key::Enter => Window::Enter,
        Key::W => Window::W,
        Key::S => Window::S,
        Key::A => Window::A,
        Key::D => Window::D,
        Key::Digit1 => Window::Key1,
        Key::Digit2 => Window::Key2,
        Key::Digit3 => Window::Key3,
    }
}
