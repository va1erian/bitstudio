//! Which controller is which player, for hosts that read controllers.

use crate::{Button, Pad};

/// The two seats, and the presses not yet given to a step.
pub struct Players<Id> {
    seats: [Option<Id>; 2],
    /// Pressed since the last step, so that a press and release within one
    /// frame is not lost.
    tapped: Vec<(Id, Button)>,
}

impl<Id> Default for Players<Id> {
    fn default() -> Self {
        Players {
            seats: [None, None],
            tapped: Vec::new(),
        }
    }
}

impl<Id: Copy + PartialEq> Players<Id> {
    /// Notes that `button` went down on the controller `id`.
    pub fn press(&mut self, id: Id, button: Button) {
        self.tapped.push((id, button));
    }

    /// The pads for one step, from what each connected controller holds. A
    /// seat whose controller is gone is freed, and a free seat is taken by the
    /// first controller without one.
    pub fn pads(&mut self, connected: &[(Id, Pad)]) -> [Pad; 2] {
        for seat in &mut self.seats {
            if seat.is_some_and(|id| !connected.iter().any(|&(other, _)| other == id)) {
                *seat = None;
            }
        }
        for &(id, _) in connected {
            if !self.seats.contains(&Some(id))
                && let Some(free) = self.seats.iter_mut().find(|seat| seat.is_none())
            {
                *free = Some(id);
            }
        }
        let pads = self.seats.map(|seat| {
            let mut pad = Pad::default();
            let Some(id) = seat else {
                return pad;
            };
            if let Some(&(_, held)) = connected.iter().find(|&&(other, _)| other == id) {
                pad = held;
            }
            for &(_, button) in self.tapped.iter().filter(|&&(other, _)| other == id) {
                pad.set(button, true);
            }
            pad
        });
        self.tapped.clear();
        pads
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Pad = Pad(0);
    const UP: Pad = Pad(Button::Up as u16);
    const DOWN: Pad = Pad(Button::Down as u16);

    #[test]
    fn controllers_take_the_seats_in_order() {
        let mut players = Players::default();
        assert_eq!(players.pads(&[(7, UP)]), [UP, NONE]);
        assert_eq!(players.pads(&[(3, DOWN), (7, UP)]), [UP, DOWN]);
    }

    #[test]
    fn a_freed_seat_goes_to_the_one_waiting_and_nobody_else_moves() {
        let mut players = Players::default();
        let third = Pad(Button::A as u16);
        players.pads(&[(1, UP), (2, DOWN), (3, third)]);
        assert_eq!(players.pads(&[(2, DOWN), (3, third)]), [third, DOWN]);
        assert_eq!(players.pads(&[(2, DOWN)]), [NONE, DOWN]);
        assert_eq!(players.pads(&[]), [NONE, NONE]);
    }

    #[test]
    fn a_tap_between_two_steps_lasts_one_step() {
        let mut players = Players::default();
        players.press(5, Button::Up);
        assert_eq!(players.pads(&[(5, NONE)]), [UP, NONE]);
        assert_eq!(players.pads(&[(5, NONE)]), [NONE, NONE]);
    }
}
