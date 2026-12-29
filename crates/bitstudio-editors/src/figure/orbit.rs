//! A camera that goes around something.

use crate::level::{Eye, MOST_CLOSER, Spot};

/// How much nearer one is after a notch of the wheel.
const NOTCH: f64 = 0.85;

/// From where on the machines cut nothing away of a figure that is seen whole.
const WHOLE: f64 = 4.0;

/// A camera that always looks at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    eye: Eye,
    middle: Spot,
    far: f64,
}

impl Orbit {
    /// One before a figure, a little to its side and above it. Figures look along `z`.
    pub fn new() -> Orbit {
        let mut eye = Eye::new();
        eye.look(0x7000, -0x0800);
        Orbit {
            eye,
            middle: [0.0; 3],
            far: 4.0,
        }
    }

    /// The camera.
    pub fn eye(&self) -> Eye {
        let mut eye = self.eye;
        let ahead = eye.turn().of([0.0, 0.0, 1.0]);
        eye.go_to([0, 1, 2].map(|axis| self.middle[axis] - ahead[axis] * self.far));
        eye
    }

    /// What [`Shot::closer`](crate::level::Shot::closer) has to be from here.
    pub fn closer(&self) -> f64 {
        (WHOLE / self.far).clamp(1.0, MOST_CLOSER)
    }

    /// Shows all around `middle` up to so far, from the side that it looks from.
    pub fn show(&mut self, middle: Spot, reach: f64) {
        self.middle = middle;
        self.far = near_enough(reach * 2.4);
    }

    /// Goes around what it looks at as if that was turned by hand, by so much to the right and
    /// down, 65536 being a full turn.
    pub fn turn(&mut self, right: i32, down: i32) {
        self.eye.look(right, down);
    }

    /// Goes nearer by so many notches of the wheel, or away.
    pub fn nearer(&mut self, notches: i32) {
        self.far = near_enough(self.far * NOTCH.powi(notches));
    }
}

impl Default for Orbit {
    fn default() -> Orbit {
        Orbit::new()
    }
}

/// How far away one can be: neither within a finger nor where nothing is left to see.
fn near_enough(far: f64) -> f64 {
    far.clamp(0.4, 150.0)
}
