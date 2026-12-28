//! The portable game pad.

use serde::{Deserialize, Serialize};
/// A pad button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Button {
    /// Direction up.
    Up = 1,
    /// Direction down.
    Down = 2,
    /// Direction left.
    Left = 4,
    /// Direction right.
    Right = 8,
    /// The main action.
    A = 16,
    /// The second action.
    B = 32,
    /// The third action.
    C = 64,
    /// Start or pause.
    Start = 128,
}

impl Button {
    /// Every button.
    pub const ALL: [Button; 8] = [
        Button::Up,
        Button::Down,
        Button::Left,
        Button::Right,
        Button::A,
        Button::B,
        Button::C,
        Button::Start,
    ];

    /// The name used in input scripts.
    pub const fn name(self) -> &'static str {
        match self {
            Button::Up => "up",
            Button::Down => "down",
            Button::Left => "left",
            Button::Right => "right",
            Button::A => "a",
            Button::B => "b",
            Button::C => "c",
            Button::Start => "start",
        }
    }

    /// The button called `name`.
    pub fn from_name(name: &str) -> Option<Button> {
        Button::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// The buttons held on one pad, in the bit layout `HalOp::Pad` returns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pad(pub u16);

impl Pad {
    /// Whether `button` is held.
    pub const fn held(self, button: Button) -> bool {
        self.0 & button as u16 != 0
    }

    /// Holds or releases `button`.
    pub fn set(&mut self, button: Button, held: bool) {
        if held {
            self.0 |= button as u16;
        } else {
            self.0 &= !(button as u16);
        }
    }
}

impl std::ops::BitOr for Pad {
    type Output = Pad;

    /// The pad of two hands on it: what either holds.
    fn bitor(self, other: Pad) -> Pad {
        Pad(self.0 | other.0)
    }
}
