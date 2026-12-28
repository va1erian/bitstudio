//! Where in its movement a figure is.

use rivet_space::figure::{Move, Pose};

/// How many ticks a second has: those of the `ticks` of a pose.
const SECOND: f64 = 60.0;

/// How long a movement is, in 60ths of a second.
pub fn length(one: &Move) -> u32 {
    ticks(&one.poses)
}

fn ticks(poses: &[Pose]) -> u32 {
    poses.iter().map(|pose| u32::from(pose.ticks)).sum()
}

/// Plays a movement, as a game does: each pose is held, and then comes the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// How far it is, in 60ths of a second, up to the [`length`] of the movement.
    at: f64,
    is_playing: bool,
    /// How fast it is, 1 being as in the game.
    pub speed: f64,
}

impl Default for Player {
    fn default() -> Player {
        Player {
            at: 0.0,
            is_playing: true,
            speed: 1.0,
        }
    }
}

impl Player {
    /// How far it is, in 60ths of a second.
    pub fn at(&self) -> f64 {
        self.at
    }

    /// Whether it goes on by itself.
    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// The number of the pose that is shown.
    pub fn pose(&self, one: &Move) -> usize {
        let mut end = 0;
        let ends = one.poses.iter().map(|pose| {
            end += u32::from(pose.ticks);
            f64::from(end)
        });
        // At the end of a movement its last pose stays.
        let pose = ends.take_while(|end| *end <= self.at).count();
        pose.min(one.poses.len().saturating_sub(1))
    }

    /// Lets time go by.
    pub fn pass(&mut self, seconds: f64, one: &Move) {
        if !self.is_playing {
            return;
        }
        let long = f64::from(length(one));
        self.at += seconds * SECOND * self.speed;
        if one.once && self.at >= long {
            (self.at, self.is_playing) = (long, false);
        } else if long > 0.0 {
            self.at %= long;
        }
    }

    /// Halts, or goes on. At the end of a movement it starts again.
    pub fn play(&mut self, one: &Move) {
        self.is_playing = !self.is_playing;
        if self.is_playing && self.at >= f64::from(length(one)) {
            self.at = 0.0;
        }
    }

    /// Plays another movement from its begin.
    pub fn start(&mut self) {
        (self.at, self.is_playing) = (0.0, true);
    }

    /// Goes to a place in the movement and halts there.
    pub fn go_to(&mut self, at: f64, one: &Move) {
        self.at = at.clamp(0.0, f64::from(length(one)));
        self.is_playing = false;
    }

    /// Goes to the pose before or after this one and halts there. After the last comes the
    /// first.
    pub fn step(&mut self, by: isize, one: &Move) {
        let count = one.poses.len() as isize;
        let pose = (self.pose(one) as isize + by).rem_euclid(count.max(1));
        let begin = ticks(&one.poses[..pose as usize]);
        self.go_to(f64::from(begin), one);
    }

    /// Stays within a movement that is shorter than it was.
    pub fn keep_in(&mut self, one: &Move) {
        self.at = self.at.min(f64::from(length(one)));
    }
}
