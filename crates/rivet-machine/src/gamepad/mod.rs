//! Game controllers as the two pads, for desktop hosts.
//!
//! The first controller found is player one and the next player two; a seat
//! that is freed goes to the next controller waiting. The d-pad and the left
//! stick give directions; the face buttons A (below) and B (right) are A and B,
//! X (left) is C and Y (above) is Y, which a 2D project has as C too. The shoulder
//! buttons, Start (or Menu) and Select (or View) are what they are called.
//!
//! A host adds these pads to those of its keyboard. On Windows the controllers
//! are only heard while a window of the program has the focus (gilrs
//! `README.md`, "Windows Gaming Input").

use crate::{Button, Pad, Players};
use gilrs::{Axis, EventType, Gamepad, GamepadId, Gilrs, MappingSource};

/// How far the stick has to be pushed to count as a direction, of 1.
const PUSHED: f32 = 0.5;

/// Every controller button that drives a pad, and what it is there.
const BINDINGS: [(gilrs::Button, Button); 12] = [
    (gilrs::Button::DPadUp, Button::Up),
    (gilrs::Button::DPadDown, Button::Down),
    (gilrs::Button::DPadLeft, Button::Left),
    (gilrs::Button::DPadRight, Button::Right),
    (gilrs::Button::South, Button::A),
    (gilrs::Button::East, Button::B),
    (gilrs::Button::West, Button::C),
    (gilrs::Button::North, Button::Y),
    // The upper ones: gilrs calls the lower ones `LeftTrigger2` and `RightTrigger2`.
    (gilrs::Button::LeftTrigger, Button::L),
    (gilrs::Button::RightTrigger, Button::R),
    (gilrs::Button::Start, Button::Start),
    (gilrs::Button::Select, Button::Select),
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
            let EventType::ButtonPressed(pressed, _) = event.event else {
                continue;
            };
            let mixed = mixes_x_and_y(&gilrs.gamepad(event.id));
            if let Some(button) = bound(in_place(pressed, mixed)) {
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
                let mixed = mixes_x_and_y(&gamepad);
                let is_down = |button| gamepad.is_pressed(in_place(button, mixed));
                (id, held(is_down, stick))
            })
            .collect();
        self.players.pads(&connected)
    }
}

/// Whether gilrs takes the left button of this controller for the upper one, and the upper
/// one for the left.
fn mixes_x_and_y(gamepad: &Gamepad<'_>) -> bool {
    let is_unknown = gamepad.mapping_source() == MappingSource::Driver;
    cfg!(target_os = "linux") && is_unknown && is_xbox(gamepad.os_name(), gamepad.vendor_id())
}

/// Whether Linux names the buttons of this controller by their letters. Its code $133 is both
/// `BTN_NORTH` and `BTN_X` (`linux/input-event-codes.h`), and X is on the left there: so it is
/// for 119 of the 120 Xbox controllers for Linux in the `gamecontrollerdb.txt` of gilrs 0.11.2,
/// while without an entry in it gilrs goes by `BTN_NORTH`.
fn is_xbox(name: &str, vendor: Option<u16>) -> bool {
    const MICROSOFT: u16 = 0x045E;
    let name = name.to_lowercase();
    vendor == Some(MICROSOFT) || name.contains("xbox") || name.contains("x-box")
}

/// What gilrs calls the button at the place of `button`, and the other way round.
fn in_place(button: gilrs::Button, mixed: bool) -> gilrs::Button {
    match button {
        gilrs::Button::North if mixed => gilrs::Button::West,
        gilrs::Button::West if mixed => gilrs::Button::North,
        other => other,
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
    fn each_button_of_a_controller_is_one_of_the_pad() {
        let only = |wanted| held(move |button| button == wanted, (0.0, 0.0));
        assert_eq!(only(gilrs::Button::South), pad(&[Button::A]));
        assert_eq!(only(gilrs::Button::East), pad(&[Button::B]));
        assert_eq!(only(gilrs::Button::West), pad(&[Button::C]));
        assert_eq!(only(gilrs::Button::North), pad(&[Button::Y]));
        assert_eq!(only(gilrs::Button::DPadLeft), pad(&[Button::Left]));
        assert_eq!(only(gilrs::Button::Start), pad(&[Button::Start]));
        assert_eq!(only(gilrs::Button::Select), pad(&[Button::Select]));
        assert_eq!(only(gilrs::Button::LeftTrigger), pad(&[Button::L]));
        assert_eq!(only(gilrs::Button::RightTrigger), pad(&[Button::R]));
        assert_eq!(only(gilrs::Button::LeftTrigger2), Pad::default());
    }

    #[test]
    fn x_is_on_the_left_of_an_xbox_controller_that_gilrs_does_not_know() {
        for (name, vendor, wanted) in [
            ("Microsoft Xbox Series S|X Controller", Some(0x045E), true),
            ("Generic X-Box pad", Some(0x0E6F), true),
            ("Controller", Some(0x045E), true),
            (
                "Sony Interactive Entertainment Wireless Controller",
                Some(0x054C),
                false,
            ),
            ("Nintendo Switch Pro Controller", None, false),
        ] {
            assert_eq!(is_xbox(name, vendor), wanted, "{name}");
        }
        let left = |mixed| in_place(gilrs::Button::North, mixed);
        assert_eq!(bound(left(true)), Some(Button::C));
        assert_eq!(bound(left(false)), Some(Button::Y));
        let upper = in_place(gilrs::Button::West, true);
        assert_eq!(bound(upper), Some(Button::Y));
        assert_eq!(in_place(gilrs::Button::South, true), gilrs::Button::South);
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
