//! The camera that a level is edited through, and what it sees where.

use std::f64::consts::TAU;

use rivet_raster::{Picture, Scene};
use rivet_space::Turn;

use super::ray::Ray;
use super::{Spot, difference, sum, times};

/// How far away the picture is for the camera of a game that does not say, in its pixels.
const LENS: f64 = 256.0;
/// The height of a game's picture in pixels, and its width for each of them.
const HIGH: f64 = 240.0;
const WIDE: f64 = 4.0 / 3.0;
/// A quarter of a full turn.
const QUARTER: i32 = 0x4000;

/// Where one looks from, and where to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Where it is.
    pub at: Spot,
    /// How far it is turned to the right, 65536 being a full turn.
    pub yaw: u16,
    /// How far it looks down, up to a quarter turn. Less than 0 is up.
    pitch: i32,
}

impl Eye {
    /// One a little behind and over the middle of the level.
    pub fn new() -> Eye {
        Eye {
            at: [0.0, 6.0, -12.0],
            yaw: 0,
            pitch: 0x1000,
        }
    }

    /// How it is turned.
    pub fn turn(&self) -> Turn {
        Turn::new([self.yaw, self.pitch as u16, 0])
    }

    /// Turns it by so much to the right and down.
    pub fn look(&mut self, right: i32, down: i32) {
        self.yaw = self.yaw.wrapping_add(right as u16);
        self.pitch = (self.pitch.saturating_add(down)).clamp(-QUARTER, QUARTER);
    }

    /// Looks straight down from so high over a place.
    pub fn look_down_on(&mut self, spot: Spot, high: f64) {
        self.at = sum(spot, [0.0, high, 0.0]);
        (self.yaw, self.pitch) = (0, QUARTER);
    }

    /// Goes so far to the right, up and forward, as it is turned.
    pub fn go(&mut self, way: Spot) {
        self.go_to(sum(self.at, self.turn().of(way)));
    }

    /// The same, but forward is along the ground and up is up.
    pub fn walk(&mut self, [right, up, forward]: Spot) {
        let yaw = Turn::new([self.yaw, 0, 0]);
        self.go_to(sum(self.at, yaw.of([right, up, forward])));
    }

    /// Goes to a place, but not so far that it is lost.
    pub fn go_to(&mut self, at: Spot) {
        const FAR: f64 = 600.0;
        self.at = at.map(|part| part.clamp(-FAR, FAR));
    }

    /// Goes where it sees all around `middle` up to so far, without turning.
    pub fn show(&mut self, middle: Spot, reach: f64) {
        let back = (reach * 2.5).clamp(4.0, 120.0);
        self.go_to(difference(
            middle,
            times(self.turn().of([0.0, 0.0, 1.0]), back),
        ));
    }

    /// Where it has a place: to the right, down as pictures have it, and away.
    pub fn seen(&self, spot: Spot) -> Spot {
        let [x, y, z] = self.turn().back(difference(spot, self.at));
        [x, -y, z]
    }
}

impl Default for Eye {
    fn default() -> Eye {
        Eye::new()
    }
}

/// The picture of an [`Eye`]: so many pixels, of which the largest part with the form of a
/// game's picture shows what the game shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The camera.
    pub eye: Eye,
    size: [f64; 2],
    lens: f64,
}

impl View {
    /// A view on a picture of `width` by `height` pixels.
    pub fn new(eye: Eye, width: u32, height: u32) -> View {
        let size = [width, height].map(|side| f64::from(side.max(1)));
        // The machines have no lens of less, or of more.
        let lens = (LENS * frame(size)[1] / HIGH).clamp(64.0, 1024.0).round();
        View { eye, size, lens }
    }

    /// An empty scene and an empty picture for it.
    pub(super) fn begin(&self) -> (Scene, Picture) {
        let [width, height] = self.size.map(|side| side as u16);
        let mut scene = Scene::new(width, height);
        scene.lens(self.lens as u16);
        (scene, Picture::new(width, height))
    }

    /// The size of the picture.
    pub fn pixels(&self) -> [u32; 2] {
        self.size.map(|side| side as u32)
    }

    /// The part with the form of a game's picture: its corner and its size.
    pub fn frame(&self) -> ([f64; 2], [f64; 2]) {
        let size = frame(self.size);
        let corner = [0, 1].map(|axis| (self.size[axis] - size[axis]) / 2.0);
        (corner, size)
    }

    /// What is under a pixel.
    pub fn ray(&self, [x, y]: [f64; 2]) -> Ray {
        let right = x - self.size[0] / 2.0;
        let down = y - self.size[1] / 2.0;
        Ray {
            from: self.eye.at,
            way: self
                .eye
                .turn()
                .of([right / self.lens, -down / self.lens, 1.0]),
        }
    }

    /// Where a place is on the picture, unless it is behind the camera.
    pub fn pixel(&self, spot: Spot) -> Option<[f64; 2]> {
        let seen = self.eye.seen(spot);
        (seen[2] >= NEAR).then(|| self.on_picture(seen))
    }

    /// Whether nothing can be on the picture that reaches so far around a place, or it is
    /// farther away than `far`: `__is_out` in `prelude/space/meshes.rv`.
    pub(super) fn is_out(&self, spot: Spot, reach: f64, far: f64) -> bool {
        let [x, y, z] = self.eye.seen(spot);
        let depth = z + reach;
        let [wide, high] = self.size.map(|side| side / 2.0 / self.lens * depth);
        depth <= 0.0 || z - reach >= far || x.abs() - reach > wide || y.abs() - reach > high
    }

    /// Where a line is on the picture, or the part of it that is before the camera.
    pub fn line(&self, ends: [Spot; 2]) -> Option<[[f64; 2]; 2]> {
        let ends = self.cut(ends)?;
        Some(ends.map(|end| self.on_picture(self.eye.seen(end))))
    }

    /// The part of a line that is before the camera.
    pub fn cut(&self, [a, b]: [Spot; 2]) -> Option<[Spot; 2]> {
        let [near_a, near_b] = [a, b].map(|end| self.eye.seen(end)[2]);
        if near_a < NEAR && near_b < NEAR {
            return None;
        }
        let cut = |(behind, far): (Spot, f64), (before, other): (Spot, f64)| {
            if far >= NEAR {
                return behind;
            }
            sum(
                behind,
                times(difference(before, behind), (NEAR - far) / (other - far)),
            )
        };
        let (a, b) = ((a, near_a), (b, near_b));
        Some([cut(a, b), cut(b, a)])
    }

    fn on_picture(&self, [x, y, z]: Spot) -> [f64; 2] {
        let [right, down] = [x, y].map(|part| part / z * self.lens);
        [self.size[0] / 2.0 + right, self.size[1] / 2.0 + down]
    }

    /// How far one goes in the picture for each unit at a place.
    pub fn scale(&self, spot: Spot) -> f64 {
        self.lens / self.eye.seen(spot)[2].max(NEAR)
    }
}

/// What is nearer is not on the picture.
const NEAR: f64 = 0.1;

/// The largest size of the form of a game's picture that fits.
fn frame([width, height]: [f64; 2]) -> [f64; 2] {
    let high = height.min(width / WIDE);
    [high * WIDE, high]
}

/// The turn and the height of a direction, in degrees: to the right from away, and down.
pub fn angles([x, y, z]: Spot) -> [f64; 2] {
    let flat = x.hypot(z);
    [x.atan2(z), (-y).atan2(flat)].map(|angle| angle * 360.0 / TAU)
}

/// The direction of a length of 1 with these [`angles`].
pub fn direction(degrees: [f64; 2]) -> Spot {
    let [(right, away), (down, flat)] = degrees.map(|angle| (angle / 360.0 * TAU).sin_cos());
    [right * flat, -down, away * flat]
}
