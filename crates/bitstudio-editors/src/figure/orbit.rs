//! A camera that goes around something.

use rivet_mir::space::Texture;
use rivet_raster::Picture;
use rivet_space::Level;
use rivet_space::level::{Light, Setting};

use crate::level::{Body, Eye, MOST_CLOSER, Shot, Spot, View, place};

/// How much nearer one is after a notch of the wheel.
const NOTCH: f64 = 0.85;

/// From where on the machines cut nothing away of a figure that is seen whole.
const WHOLE: f64 = 4.0;

/// The way of the light, as the camera has it: from over its left shoulder. So the side that
/// one looks at is never in the shade.
const LIGHT: Spot = [0.5, -0.8, 1.0];

/// A quarter of a full turn.
const QUARTER: i32 = 0x4000;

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

    /// Draws `bodies` on what `view` shows, which is seen from here. They are in the light
    /// that a new level has, but from the camera's side.
    pub fn draw(&self, view: &View, bodies: &[Body<'_>], textures: &[Texture]) -> Picture {
        let mut level = Level::begun();
        if let Some(light) = level.light() {
            let way = place(view.eye.turn().of(LIGHT));
            level.set(Setting::Light(Light { way, ..light }));
        }
        let shot = Shot {
            level: &level,
            textures,
            closer: self.closer(),
        };
        shot.draw(view, bodies, false)
    }

    /// What [`Shot::closer`] has to be from here.
    pub(super) fn closer(&self) -> f64 {
        (WHOLE / self.far).clamp(1.0, MOST_CLOSER)
    }

    /// The place that it looks at.
    pub fn middle(&self) -> Spot {
        self.middle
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

    /// Looks at what is so many units to the right and up from here.
    pub fn shift(&mut self, right: f64, up: f64) {
        let mut middle = self.eye;
        middle.at = self.middle;
        middle.go([right, up, 0.0]);
        self.middle = middle.at;
    }

    /// Looks along the nearest axis.
    pub fn straighten(&mut self) {
        let from = self.eye.turn().of([0.0, 0.0, 1.0]);
        let down = (-from[1]).asin() / std::f64::consts::FRAC_PI_2 * f64::from(QUARTER);
        let off = |angle: i32| (angle + QUARTER / 2).div_euclid(QUARTER) * QUARTER - angle;
        let down = off(down.round() as i32);
        self.eye.look(off(i32::from(self.eye.yaw)), down);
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
