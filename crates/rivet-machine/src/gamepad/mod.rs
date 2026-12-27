//! Game controllers as the two pads, for desktop hosts.
//!
//! The first controller found is player one and the next player two; a seat
//! that is freed goes to the next controller waiting. The d-pad and the left
//! stick give directions; the face buttons A (below) and B (right) are A and B,
//! X (left) and Y (above) are both C, and Start (or Menu) is Start.
//!
//! A host adds these pads to those of its keyboard. On Windows the controllers
//! are only heard while a window of the program has the focus (gilrs
//! `README.md`, "Windows Gaming Input").

mod players;

use crate::{Button, Pad};
use gilrs::{Axis, EventType, GamepadId, Gilrs};
use players::Players;

/// How far the stick has to be pushed to count as a direction, of 1.
const PUSHED: f32 = 0.5;

/// Every controller button that drives a pad, and what it is there.
const BINDINGS: [(gilrs::Button, Button); 9] = [
    (gilrs::Button::DPadUp, Button::Up),
    (gilrs::Button::DPadDown, Button::Down),
    (gilrs::Button::DPadLeft, Button::Left),
    (gilrs::Button::DPadRight, Button::Right),
    (gilrs::Button::South, Button::A),
    (gilrs::Button::East, Button::B),
    (gilrs::Button::West, Button::C),
    (gilrs::Button::North, Button::C),
    (gilrs::Button::Start, Button::Start),
];

/// The controllers plugged in.
pub struct Gamepads {
    /// Nothing where the system offers no way to read controllers.
    gilrs: Option<Gilrs>,
    players: Players<GamepadId>,
}

impl Gamepads {
    /// Starts listening to controllers. If that cannot be done, says why on
    /// standard error and reports no button ever.
    pub fn open() -> Gamepads {
        let gilrs = Gilrs::new()
            .inspect_err(|problem| eprintln!("no game controllers: {problem}"))
            .ok();
        Gamepads {
            gilrs,
            players: Players::default(),
        }
    }

    /// The pads for one step: what is held now, and what was pressed since the
    /// last call.
    pub fn pads(&mut self) -> [Pad; 2] {
        let Some(gilrs) = &mut self.gilrs else {
            return [Pad::default(); 2];
        };
        while let Some(event) = gilrs.next_event() {
            if let EventType::ButtonPressed(pressed, _) = event.event
                && let Some(button) = bound(pressed)
            {
                self.players.press(event.id, button);
            }
        }
        let connected: Vec<(GamepadId, Pad)> = gilrs
            .gamepads()
            .map(|(id, gamepad)| {
                // Up is positive: gilrs turns round the Y of backends that give
                // it downwards (`axis_value` in gilrs 0.11.2 `src/gamepad.rs`).
                let stick = (
                    gamepad.value(Axis::LeftStickX),
                    gamepad.value(Axis::LeftStickY),
                );
                (id, held(|button| gamepad.is_pressed(button), stick))
            })
            .collect();
        self.players.pads(&connected)
    }
}

/// The pad button that `button` of a controller is, if any.
fn bound(button: gilrs::Button) -> Option<Button> {
    BINDINGS
        .iter()
        .find(|(from, _)| *from == button)
        .map(|&(_, to)| to)
}

/// The pad of a controller with the buttons `is_down` accepts held and its
/// left stick at `(x, y)`, up being positive.
fn held(is_down: impl Fn(gilrs::Button) -> bool, (x, y): (f32, f32)) -> Pad {
    let mut pad = Pad::default();
    for (from, to) in BINDINGS {
        if is_down(from) {
            pad.set(to, true);
        }
    }
    for (pushed, button) in [
        (y >= PUSHED, Button::Up),
        (y <= -PUSHED, Button::Down),
        (x <= -PUSHED, Button::Left),
        (x >= PUSHED, Button::Right),
    ] {
        if pushed {
            pad.set(button, true);
        }
    }
    pad
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(buttons: &[Button]) -> Pad {
        let mut pad = Pad::default();
        for &button in buttons {
            pad.set(button, true);
        }
        pad
    }

    #[test]
    fn face_buttons_dpad_and_start_are_the_pad() {
        let only = |wanted| held(move |button| button == wanted, (0.0, 0.0));
        assert_eq!(only(gilrs::Button::South), pad(&[Button::A]));
        assert_eq!(only(gilrs::Button::East), pad(&[Button::B]));
        assert_eq!(only(gilrs::Button::West), pad(&[Button::C]));
        assert_eq!(only(gilrs::Button::North), pad(&[Button::C]));
        assert_eq!(only(gilrs::Button::DPadLeft), pad(&[Button::Left]));
        assert_eq!(only(gilrs::Button::Start), pad(&[Button::Start]));
        assert_eq!(only(gilrs::Button::Select), Pad::default());
    }

    #[test]
    fn the_stick_counts_once_pushed_far_enough_and_gives_diagonals() {
        let stick = |x, y| held(|_| false, (x, y));
        assert_eq!(stick(0.49, -0.49), Pad::default());
        assert_eq!(stick(0.0, 1.0), pad(&[Button::Up]));
        assert_eq!(stick(-0.7, -0.7), pad(&[Button::Down, Button::Left]));
        assert_eq!(stick(0.5, 0.0), pad(&[Button::Right]));
    }
}
