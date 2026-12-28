//! Sounds and songs for a machine whose sound processor plays them by itself.
//!
//! The library plays the notes of the other machines, a frame at a time, from a
//! table (`prelude/sound.rv` of `rivet-compiler`). What is played is the same.

/// How notes are played, and with what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Style {
    /// Which of [`Assets::instruments`](crate::assets::Assets::instruments).
    pub instrument: u8,
    /// The volume a note loses per tick, in quarters of a step, 0..=60.
    pub decay: u8,
    /// What its pitch rises per tick, in sixteenths of a semitone.
    pub slide: i16,
    /// How far its pitch swings, in the same unit, 0..=15.
    pub vibrato: u8,
}

/// The lowest note there is, as a MIDI number: `Cb1` in a sound file.
pub const LOWEST_NOTE: u8 = 23;

/// What a track does at one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The note before is let go.
    Silence,
    /// The note before goes on.
    Hold,
    /// Strikes a note in the style of the track: its MIDI number, not below
    /// [`LOWEST_NOTE`].
    Note(u8),
    /// Strikes a note in a style of its own.
    Hit(Style, u8),
}

/// The notes of one voice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    /// How its notes are played, unless a step says otherwise.
    pub style: Style,
    /// How loud a note begins, 0..=15.
    pub volume: u8,
    /// The ticks a step lasts, at least 1. There are 60 in a second.
    pub speed: u8,
    /// Of an effect, 0..=3: it makes room only for one that is not below it. A track
    /// of a song has nothing to make room for.
    pub priority: u8,
    /// Of a track of a song in a 3D project, 0..=3: those of a layer are turned down
    /// together.
    pub layer: u8,
    /// At least one.
    pub steps: Vec<Step>,
}

/// All that a program can play.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Score {
    /// Played once, on one of the voices 4 and 5.
    /// [`HalOp::Effect`](crate::HalOp::Effect) numbers them from 1.
    pub effects: Vec<Track>,
    /// Up to four tracks each, for the voices from 0 on, that repeat.
    /// [`HalOp::Song`](crate::HalOp::Song) numbers them from 1.
    pub songs: Vec<Vec<Track>>,
}
