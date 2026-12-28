//! The text form of a figure: a model in parts, and its movements.
//!
//! ```text
//! # Somebody who can stand and walk.
//! part body   models/body.mesh   0 1.1 0
//! part head   models/head.mesh   0 0.7 0      on=body
//! part arm    models/arm.mesh    -0.5 0.6 0   on=body
//! part hand   0 -0.6 0           on=arm
//!
//! move stand
//! pose 60
//!
//! move walk
//! pose 4  arm=0,30,0
//! pose 4  body=0,0,5,0,0.05,0  arm=0,-30,0
//!
//! move fall once
//! pose 8  body=0,80,0
//!
//! moves models/other.figure
//! ```
//!
//! `part NAME FILE x y z` puts the middle of a mesh there, counted from the middle of the
//! part it is `on`, or from the ground below the figure. A part without a file is only a place.
//! A mesh turns about its middle, so that of an arm is its shoulder.
//!
//! `pose TICKS` holds the figure for so many 60ths of a second. A part that it names is
//! turned by yaw, pitch and roll in degrees, in the order of `Turn`, and moved by three more
//! numbers if they are there; with what is on it. `lamp=off` leaves a part out, and what is
//! on it. All other parts are as they were put.
//!
//! The first movement is the one that a figure begins with. A movement starts again at its
//! end, or stays there if it is only `once`. `moves` takes those of another file whose names are
//! not here yet, for the parts that have the same names.

mod load;
mod posed;
mod read;

use crate::Error;

pub use posed::{Posed, Stance};

/// The most parts of a figure.
pub const MAX_PARTS: usize = 16;

/// The most movements of a figure, with those of other files.
pub const MAX_MOVES: usize = 64;

/// The most poses of a movement.
pub const MAX_POSES: usize = 128;

/// A figure as it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Figure {
    /// What it is made of. One that is on another comes after that.
    pub parts: Vec<Part>,
    /// Its own movements.
    pub moves: Vec<Move>,
    /// The files that it takes more movements from, and the line of each.
    pub others: Vec<(String, usize)>,
}

/// A part of a figure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// What poses and programs call it.
    pub name: String,
    /// The file of its mesh, from the project's folder, if it is not only a place.
    pub mesh: Option<String>,
    /// Where its middle is, in parts of a [`UNIT`](rivet_mir::space::UNIT).
    pub at: [i16; 3],
    /// Which part it is on.
    pub on: Option<usize>,
    /// The line it is on.
    pub line: usize,
}

/// A movement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// What programs call it.
    pub name: String,
    /// Whether it stays at its end, and does not start again.
    pub once: bool,
    /// The poses in their order, of which there is at least one.
    pub poses: Vec<Pose>,
    /// The line where it begins.
    pub line: usize,
}

/// A pose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pose {
    /// How long it is held, in 60ths of a second.
    pub ticks: u8,
    /// The parts that are not as they were put.
    pub parts: Vec<(usize, Held)>,
}

/// What a pose does with a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// It is left out, with what is on it.
    Off,
    /// It is turned and moved.
    Turned {
        /// Yaw, pitch and roll, 65536 being a full turn.
        turn: [u16; 3],
        /// How far, in parts of a [`UNIT`](rivet_mir::space::UNIT).
        by: [i16; 3],
    },
}

impl Figure {
    /// Reads the text of a `.figure` file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Figure, Error> {
        read::figure(text)
    }

    /// Adds the movements of `other` that this one has none of the same name for. Their poses
    /// are for the parts with the same names here; others are passed over.
    ///
    /// # Errors
    ///
    /// When there are too many then.
    pub fn take_moves(&mut self, other: &Figure) -> Result<(), String> {
        let here = |part: usize| {
            let name = &other.parts[part].name;
            self.parts.iter().position(|part| part.name == *name)
        };
        let known = |part: &(usize, Held)| Some((here(part.0)?, part.1));
        let is_new = |one: &&Move| self.moves.iter().all(|own| own.name != one.name);
        let pose = |pose: &Pose| Pose {
            ticks: pose.ticks,
            parts: pose.parts.iter().filter_map(known).collect(),
        };
        let taken = other.moves.iter().filter(is_new).map(|one| Move {
            poses: one.poses.iter().map(pose).collect(),
            ..one.clone()
        });
        let taken: Vec<Move> = taken.collect();
        if self.moves.len() + taken.len() > MAX_MOVES {
            return Err(format!("a figure has at most {MAX_MOVES} movements"));
        }
        self.moves.extend(taken);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
