//! What the keyboard says to the pads, one step at a time.

use crate::Pad;
use crate::keys::Key;
use minifb::Key as Raw;
use std::cell::RefCell;
use std::rc::Rc;

/// The keys pressed since the last step, as the window reports them, so that a
/// press and release within one frame is not lost.
#[derive(Clone, Default)]
pub(super) struct Taps(Rc<RefCell<Vec<Raw>>>);

impl Taps {
    pub(super) fn take(&self) -> Vec<Raw> {
        self.0.take()
    }
}

impl minifb::InputCallback for Taps {
    fn add_char(&mut self, _: u32) {}

    fn set_key_state(&mut self, key: Raw, down: bool) {
        if down {
            self.0.borrow_mut().push(key);
        }
    }
}

/// Turns held and tapped keys into pads.
#[derive(Default)]
pub(super) struct Keyboard {
    /// Keys the window called held while another had the focus. It never
    /// hears of their release, so they count again only once pressed anew.
    stale: Vec<Raw>,
}

impl Keyboard {
    /// The pads for one step: `active` says whether the window has the focus,
    /// `held` is what it believes is down and `tapped` what was pressed since
    /// the last step.
    pub(super) fn pads(&mut self, active: bool, held: &[Raw], tapped: &[Raw]) -> [Pad; 2] {
        if !active {
            self.stale = held.to_vec();
            return [Pad::default(); 2];
        }
        self.stale
            .retain(|key| held.contains(key) && !tapped.contains(key));
        crate::keys::pads(|key| {
            let raw = name(key);
            tapped.contains(&raw) || held.contains(&raw) && !self.stale.contains(&raw)
        })
    }
}

fn name(key: Key) -> Raw {
    match key {
        Key::Up => Raw::Up,
        Key::Down => Raw::Down,
        Key::Left => Raw::Left,
        Key::Right => Raw::Right,
        Key::Z => Raw::Z,
        Key::X => Raw::X,
        Key::C => Raw::C,
        Key::Enter => Raw::Enter,
        Key::W => Raw::W,
        Key::S => Raw::S,
        Key::A => Raw::A,
        Key::D => Raw::D,
        Key::Digit1 => Raw::Key1,
        Key::Digit2 => Raw::Key2,
        Key::Digit3 => Raw::Key3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;
    use minifb::InputCallback;

    #[test]
    fn a_tap_between_two_steps_lasts_one_step() {
        let taps = Taps::default();
        let mut window = taps.clone();
        window.set_key_state(Raw::Z, true);
        window.set_key_state(Raw::Z, false);
        let mut keyboard = Keyboard::default();
        assert!(keyboard.pads(true, &[], &taps.take())[0].held(Button::A));
        assert_eq!(keyboard.pads(true, &[], &taps.take()), [Pad::default(); 2]);
    }

    #[test]
    fn keys_do_not_stick_when_the_focus_leaves() {
        let mut keyboard = Keyboard::default();
        let held = [Raw::Left];
        assert!(keyboard.pads(true, &held, &[])[0].held(Button::Left));
        assert_eq!(keyboard.pads(false, &held, &[]), [Pad::default(); 2]);
        // Released elsewhere: the window still believes it is down.
        assert_eq!(keyboard.pads(true, &held, &[]), [Pad::default(); 2]);
        assert!(keyboard.pads(true, &held, &held)[0].held(Button::Left));
        assert!(keyboard.pads(true, &held, &[])[0].held(Button::Left));
    }
}
