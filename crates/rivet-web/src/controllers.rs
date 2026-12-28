//! The game controllers of a page as pads.
//!
//! The page reads them with the Gamepad API and hands over each one before a
//! step. Their buttons and axes are numbered as in the API's "standard" layout,
//! as listed in gilrs-core 0.6.8 `src/platform/wasm/gamepad.rs`
//! (`native_ev_codes::BUTTONS` and `AXES`). A controller that the browser does
//! not know is read the same way, for lack of anything better.

use rivet_machine::{Button, Pad, Players};

/// How far the stick has to be pushed to count as a direction, of 1.
const PUSHED: f32 = 0.5;

/// Every button of the standard layout that drives a pad, by its number. The
/// meanings are those of the desktop player.
const BINDINGS: [(u32, Button); 12] = [
    (0, Button::A),
    (1, Button::B),
    (2, Button::C),
    (3, Button::Y),
    (4, Button::L),
    (5, Button::R),
    (8, Button::Select),
    (9, Button::Start),
    (12, Button::Up),
    (13, Button::Down),
    (14, Button::Left),
    (15, Button::Right),
];

/// The controllers read since the last step, and who plays with which.
#[derive(Default)]
pub(crate) struct Controllers {
    read: Vec<(u32, Pad)>,
    seats: Players<u32>,
}

impl Controllers {
    /// Takes the controller `index`: bit `n` of `buttons` says that button `n`
    /// is down, and `(x, y)` is the left stick, down being positive.
    pub(crate) fn read(&mut self, index: u32, buttons: u32, x: f32, y: f32) {
        self.read.push((index, pad(buttons, x, y)));
    }

    /// The pads for one step, from what was read for it.
    pub(crate) fn pads(&mut self) -> [Pad; 2] {
        let pads = self.seats.pads(&self.read);
        self.read.clear();
        pads
    }
}

fn pad(buttons: u32, x: f32, y: f32) -> Pad {
    let mut pad = Pad::default();
    for (number, button) in BINDINGS {
        if buttons & (1 << number) != 0 {
            pad.set(button, true);
        }
    }
    for (pushed, button) in [
        (y <= -PUSHED, Button::Up),
        (y >= PUSHED, Button::Down),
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

    fn only(buttons: &[Button]) -> Pad {
        let mut pad = Pad::default();
        for &button in buttons {
            pad.set(button, true);
        }
        pad
    }

    #[test]
    fn each_button_of_a_controller_is_one_of_the_pad() {
        for (number, button) in BINDINGS {
            assert_eq!(pad(1 << number, 0.0, 0.0), only(&[button]));
        }
        // The lower one on the left shoulder.
        assert_eq!(pad(1 << 6, 0.0, 0.0), Pad::default());
    }

    #[test]
    fn the_stick_counts_once_pushed_far_enough() {
        assert_eq!(pad(0, 0.49, -0.49), Pad::default());
        assert_eq!(pad(0, 0.0, -1.0), only(&[Button::Up]));
        assert_eq!(pad(0, -0.7, 0.7), only(&[Button::Down, Button::Left]));
        assert_eq!(pad(0, f32::NAN, f32::NAN), Pad::default());
    }

    #[test]
    fn two_controllers_are_two_players_and_last_one_step() {
        let mut controllers = Controllers::default();
        controllers.read(2, 1, 0.0, 0.0);
        controllers.read(3, 2, 0.0, 0.0);
        assert_eq!(controllers.pads(), [only(&[Button::A]), only(&[Button::B])]);
        assert_eq!(controllers.pads(), [Pad::default(); 2]);
    }
}
