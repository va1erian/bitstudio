//! What the sources say about songs and effects.

mod instrument;
mod limits;
mod names;
mod read;
mod recordings;
mod roll;
mod script;
#[cfg(test)]
mod tests;
mod values;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

use rivet_compiler::settings::{Field, LAYER, MANNER, SPEED, VOLUME};
use rivet_compiler::{Source, Usage};
use rivet_project::{Kind as Project, Target};

use crate::text::{Item, Place};
pub use instrument::{Fm, Instrument, OPERATORS, Recorded, builtin};
pub use limits::{Limit, TOP, limits};
pub use recordings::Recordings;
pub use roll::{Lane, Mark, Roll};
pub(crate) use script::key_buttons;
pub use script::{KEYS, LOWEST_KEY, Script, Voice, word};
pub use values::{Origin, Switch, Value};

/// What a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// `music`: tracks that go round, up to four of them or eight in a 3D project.
    Song,
    /// `sound`: one track, played once.
    Effect,
}

/// A step of a track.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// `.`: lets go.
    Rest,
    /// `-`: goes on.
    Hold,
    /// `C4`: strikes a note, given as its MIDI number.
    Note(u8),
    /// `kick`: strikes an instrument at its own pitch.
    Named(String),
}

/// The numbers a track has, in the order of [`Track::settings`]. Only tracks of songs in 3D
/// projects have the last.
pub const TRACK: [Field; 6] = [VOLUME, SPEED, MANNER[0], MANNER[1], MANNER[2], LAYER];

/// A track as it is played, with what it leaves out filled in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// What plays its notes. `None` when the text names nothing and the track
    /// only strikes instruments by name.
    pub instrument: Option<String>,
    /// Whether the text names it.
    pub named: bool,
    /// Frames per step.
    pub speed: u32,
    /// The settings [`TRACK`].
    pub settings: [Value; TRACK.len()],
    /// Its `notes`, as the text has them.
    pub notes: String,
    /// The steps; empty only when the text has a mistake.
    pub steps: Vec<Step>,
    /// The steps that begin after a `|` or a line break.
    pub bars: Vec<usize>,
}

impl Track {
    /// How long one round of the track is.
    pub fn frames(&self) -> u32 {
        self.steps.len() as u32 * self.speed
    }

    /// How loud it is.
    pub fn volume(&self) -> i16 {
        self.settings[0].number
    }
}

/// What is wrong with a declaration, by machine: an instrument may lack the part
/// that one of them plays.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problems {
    /// What the declaration is for.
    project: Project,
    found: Vec<(Target, String)>,
}

impl Problems {
    /// Why `target` cannot play it.
    pub fn on(&self, target: Target) -> Option<&str> {
        let found = self.found.iter().find(|(other, _)| *other == target);
        found.map(|(_, message)| message.as_str())
    }

    /// Why no machine can play it.
    pub fn everywhere(&self) -> Option<&str> {
        let mut targets = self.project.targets().iter();
        let all = targets.all(|target| self.on(*target).is_some());
        all.then(|| self.found[0].1.as_str())
    }
}

/// A song or an effect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    /// Its name in the program.
    pub name: String,
    /// Which of the two it is.
    pub kind: Kind,
    /// The `speed` of a song, which its tracks have unless they say otherwise.
    pub speed: Value,
    /// The `priority` of an effect.
    pub priority: Value,
    /// Its tracks, in the order of the text.
    pub tracks: Vec<Track>,
    /// What is wrong with its text.
    pub problems: Problems,
    /// Its declaration, with numbers in place of expressions.
    text: String,
}

impl Piece {
    /// How long one round of its longest track is.
    pub fn frames(&self) -> u32 {
        self.tracks.iter().map(Track::frames).max().unwrap_or(0)
    }

    /// The frames after which it is over; a song never is.
    pub fn effect_frames(&self) -> Option<u32> {
        (self.kind == Kind::Effect).then(|| self.frames())
    }

    /// Where its own settings are.
    pub fn place(&self) -> Place {
        Place::of(Item::Piece(self.name.clone()))
    }

    /// Where the settings of a track are. An effect is its only track.
    pub fn track_place(&self, track: usize) -> Place {
        match self.kind {
            Kind::Song => self.place().block(track),
            Kind::Effect => self.place(),
        }
    }
}

/// The songs, effects and instruments of a project, by file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    /// What the project is made for, which decides the machines.
    project: Project,
    /// What it was read from.
    sources: Arc<[Source]>,
    pieces: BTreeMap<String, Vec<Arc<Piece>>>,
    instruments: BTreeMap<String, Vec<Arc<Instrument>>>,
    /// What the instruments play that are recordings.
    recordings: Recordings,
    /// The room that the instruments take in the whole program.
    usage: Usage,
}

impl Default for Book {
    fn default() -> Book {
        Book {
            project: Project::default(),
            sources: Arc::new([]),
            pieces: BTreeMap::new(),
            instruments: BTreeMap::new(),
            recordings: Recordings::default(),
            usage: Usage::default(),
        }
    }
}

impl Book {
    /// What the project is made for.
    pub fn project(&self) -> Project {
        self.project
    }

    /// The pieces that `file` declares: the songs and then the effects, each in
    /// the order of the text.
    pub fn pieces(&self, file: &str) -> &[Arc<Piece>] {
        self.pieces.get(file).map_or(&[], Vec::as_slice)
    }

    /// The instruments that `file` declares.
    pub fn instruments(&self, file: &str) -> &[Arc<Instrument>] {
        self.instruments.get(file).map_or(&[], Vec::as_slice)
    }

    /// The room that the instruments take which the project plays.
    pub fn usage(&self) -> Usage {
        self.usage
    }

    /// Every instrument a track can name: the project's, and the language's
    /// that the project does not replace.
    pub fn band(&self) -> Vec<Arc<Instrument>> {
        let mut band: Vec<_> = self.instruments.values().flatten().cloned().collect();
        for other in builtin() {
            if !band.iter().any(|own| own.name == other.name) {
                band.push(other.clone());
            }
        }
        band
    }
}
