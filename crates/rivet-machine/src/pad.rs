//! The portable game pad.

use serde::{Deserialize, Serialize};
/// A pad button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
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
    /// The fourth action. This and the ones below are for 3D projects.
    Y = 256,
    /// The left shoulder button.
    L = 512,
    /// The right shoulder button.
    R = 1024,
    /// Select.
    Select = 2048,
}

impl Button {
    /// Every button.
    pub const ALL: [Button; 12] = [
        Button::Up,
        Button::Down,
        Button::Left,
        Button::Right,
        Button::A,
        Button::B,
        Button::C,
        Button::Start,
        Button::Y,
        Button::L,
        Button::R,
        Button::Select,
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
            Button::Y => "y",
            Button::L => "l",
            Button::R => "r",
            Button::Select => "select",
        }
    }

    /// The button called `name`.
    pub fn from_name(name: &str) -> Option<Button> {
        Button::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// Where the stick of a pad is: from -127 to 127 each way, and 0 where it rests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stick {
    /// To the right.
    pub x: i8,
    /// Up, away from whoever holds it.
    pub up: i8,
}

impl Stick {
    /// How far it goes each way.
    pub const MOST: i8 = 127;
    /// How far it is pushed for a direction to be held: half of its way.
    const HELD: i8 = 64;
    /// How far of 1 it may be from the middle and still rest. No game sees less
    /// (`rivet-compiler/src/prelude/space/stick.rv`), so it need not be in a list of what was held.
    const RESTS: f32 = 0.25;

    /// The stick of a controller that says how far of 1 it is pushed. What is no number is 0.
    fn pushed(x: f32, up: f32) -> Stick {
        if x.hypot(up) < Stick::RESTS {
            return Stick::default();
        }
        let part = |part: f32| (part.clamp(-1.0, 1.0) * f32::from(Stick::MOST)).round() as i8;
        Stick {
            x: part(x),
            up: part(up),
        }
    }

    /// The directions it holds, for the games that have no name for it.
    fn directions(self) -> Pad {
        let mut held = Pad::default();
        for (far, button) in [
            (self.up, Button::Up),
            (-self.up, Button::Down),
            (-self.x, Button::Left),
            (self.x, Button::Right),
        ] {
            held.set(button, far >= Stick::HELD);
        }
        held
    }

    fn how_far(self) -> i32 {
        i32::from(self.x).pow(2) + i32::from(self.up).pow(2)
    }
}

/// What is held on one pad: the buttons in the bits that `HalOp::Pad` returns, and the stick
/// in the 16 bits above them, as `HalOp::Stick` returns it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pad(pub u32);

impl Pad {
    /// Whether `button` is held.
    pub const fn held(self, button: Button) -> bool {
        self.0 & button as u32 != 0
    }

    /// The buttons alone, as `HalOp::Pad` returns them.
    pub const fn buttons(self) -> u16 {
        self.0 as u16
    }

    /// The stick as `HalOp::Stick` returns it: `x` in the low byte and `up` in the high one.
    pub const fn stick_bits(self) -> u16 {
        (self.0 >> 16) as u16
    }

    /// Where the stick is.
    pub const fn stick(self) -> Stick {
        let [x, up] = self.stick_bits().to_le_bytes();
        Stick {
            x: x.cast_signed(),
            up: up.cast_signed(),
        }
    }

    /// The same buttons with the stick there.
    #[must_use]
    pub const fn with_stick(self, stick: Stick) -> Pad {
        let bits = u16::from_le_bytes([stick.x.cast_unsigned(), stick.up.cast_unsigned()]);
        Pad(self.0 & 0xFFFF | (bits as u32) << 16)
    }

    /// Pushes the stick of a controller so far of 1. From half of that on it holds the
    /// directions too.
    pub fn push(&mut self, x: f32, up: f32) {
        let stick = Stick::pushed(x, up);
        *self = Pad(self.0 | stick.directions().0).with_stick(stick);
    }

    /// The buttons that a finger is on: without the stick and the directions that it holds.
    #[must_use]
    pub fn without_stick(self) -> Pad {
        Pad(self.0 & !self.stick().directions().0).with_stick(Stick::default())
    }

    /// Holds or releases `button`.
    pub fn set(&mut self, button: Button, held: bool) {
        if held {
            self.0 |= button as u32;
        } else {
            self.0 &= !(button as u32);
        }
    }

    /// What a machine of 2D projects gets, whose pad has three actions and no stick: the
    /// fourth is the third one too, so that a hand on a controller finds it, and the others
    /// are nothing.
    #[must_use]
    pub fn with_three_actions(mut self) -> Pad {
        if self.held(Button::Y) {
            self.set(Button::C, true);
        }
        Pad(self.0 & 0xFF)
    }
}

impl std::ops::BitOr for Pad {
    type Output = Pad;

    /// The pad of two hands on it: what either holds, and the stick that is pushed farther.
    fn bitor(self, other: Pad) -> Pad {
        let [one, two] = [self, other].map(Pad::stick);
        let stick = if two.how_far() > one.how_far() {
            two
        } else {
            one
        };
        Pad(self.0 | other.0).with_stick(stick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pad_with_three_actions_has_the_fourth_on_the_third() {
        for button in Button::ALL {
            let wanted = match button {
                Button::Y => Button::C as u32,
                Button::L | Button::R | Button::Select => 0,
                other => other as u32,
            };
            let mut pad = Pad(button as u32 | Button::Up as u32);
            pad.push(0.0, 1.0);
            assert_eq!(pad.with_three_actions(), Pad(wanted | Button::Up as u32));
        }
    }

    fn pushed(x: f32, up: f32) -> Pad {
        let mut pad = Pad::default();
        pad.push(x, up);
        pad
    }

    #[test]
    fn a_stick_pushed_far_enough_holds_directions() {
        let directions = |x, up| pushed(x, up).buttons();
        let [right, down, left] = [Button::Right, Button::Down, Button::Left].map(|b| b as u16);
        assert_eq!(directions(0.49, -0.49), 0);
        assert_eq!(directions(0.0, 1.0), Button::Up as u16);
        assert_eq!(directions(-0.7, -0.7), down | left);
        assert_eq!(directions(0.5, 0.0), right);
        assert_eq!(directions(f32::NAN, f32::NAN), 0);
    }

    #[test]
    fn a_stick_keeps_its_place_and_rests_near_the_middle() {
        let at = |x, up| pushed(x, up).stick();
        assert_eq!(at(1.0, -1.0), Stick { x: 127, up: -127 });
        assert_eq!(at(-0.25, 0.5), Stick { x: -32, up: 64 });
        assert_eq!(at(9.0, f32::NEG_INFINITY), Stick { x: 127, up: -127 });
        for (x, up) in [(0.2, -0.1), (0.0, 0.24), (f32::NAN, 1.0)] {
            assert_eq!(at(x, up).x, 0, "{x}, {up}");
        }
        assert_eq!(at(0.2, -0.1), Stick::default());
        // The buttons stay as they are.
        let mut pad = Pad(Button::A as u32);
        pad.push(-0.3, 0.0);
        assert_eq!(pad.buttons(), Button::A as u16);
    }

    #[test]
    fn a_pad_without_its_stick_has_no_directions_of_it() {
        let mut pad = Pad(Button::A as u32 | Button::Up as u32);
        pad.push(0.55, 0.3);
        assert!(pad.held(Button::Right));
        assert_eq!(
            pad.without_stick(),
            Pad(Button::A as u32 | Button::Up as u32)
        );
    }

    #[test]
    fn two_hands_hold_the_buttons_of_both_and_the_stick_pushed_farther() {
        let [mut one, mut two] = [Pad(Button::A as u32), Pad(Button::B as u32)];
        one.push(0.3, 0.1);
        two.push(-0.4, 0.0);
        let both = Pad(Button::A as u32 | Button::B as u32).with_stick(two.stick());
        assert_eq!([one | two, two | one], [both; 2]);
    }
}
