//! What a user does on a Sound face.

use rivet_project::Target;

use crate::model::Kind;
use crate::text::Edit;

/// What the user does in a [`SoundView`](super::SoundView).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoundMsg {
    /// Chooses what is in a row of the list.
    Choose(usize),
    /// Plays what is chosen, or stops it.
    Play,
    /// Plays the song or the effect from this frame on, or stops it.
    PlayFrom(u32),
    /// Lets a note be heard, unless something else plays.
    Strike(Struck),
    /// Plays what is in a row from the beginning.
    Again(usize),
    /// Wants to hear a machine.
    Hear(Target),
    /// Changes the text.
    Edit {
        /// The changes, all of them together one step to undo.
        edits: Vec<Edit>,
        /// Whether this is it. Otherwise the user is still dragging, and only
        /// wants to see and hear what it would be.
        done: bool,
        /// A note to hear if nothing else plays.
        note: Option<Struck>,
    },
    /// Gives up a drag: everything is as the text says again.
    Revert,
    /// The keyboard is elsewhere: lets the piano's key go and gives up a drag.
    LetGo,
    /// Holds a key of the piano, or none.
    Key(Option<u8>),
    /// Uses a button.
    Do(Action),
    /// Looks at something else, which changes no text.
    Look(Look),
    /// Wants to be asked for something that has to be typed.
    Ask(Question),
}

/// What has to be typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Another name for what is chosen.
    Name,
    /// How long the bars and lines of the track's notes are.
    Bars,
}

impl SoundMsg {
    /// A change without a note to hear.
    pub(super) fn edit(edits: Vec<Edit>, done: bool) -> SoundMsg {
        SoundMsg::Edit {
            edits,
            done,
            note: None,
        }
    }
}

/// A note that is struck.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Struck {
    /// A key, from 0, of what the piano plays.
    Key(u8),
    /// An instrument, at the pitch it has of its own.
    Named(String),
}

/// What is done to a track of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackAction {
    /// Adds a silent one like it.
    Add,
    /// Adds a copy of it.
    Copy,
    /// Puts it before the one to its left.
    Left,
    /// Puts it after the one to its right.
    Right,
    /// Takes it out.
    Remove,
}

/// What is done to the notes that are selected, or else to the one at the
/// cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteAction {
    /// Selects all of the track.
    SelectAll,
    /// Makes them silent.
    Clear,
    /// Raises them by semitones.
    Raise(i8),
    /// Puts them once more after themselves.
    Repeat,
}

/// A part of an instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// What the Mega Drive plays.
    Fm,
    /// What the PC and the Super Nintendo play.
    Wave,
}

/// A wave to start from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// The note alone.
    Sine,
    /// Every harmonic, falling.
    Saw,
    /// The odd harmonics.
    Square,
    /// The odd harmonics, falling quickly.
    Triangle,
    /// Octaves and fifths.
    Organ,
}

/// What a button changes in the text. The view makes [`Edit`]s of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Adds a song or an effect.
    NewPiece(Kind),
    /// Adds an instrument.
    NewInstrument,
    /// Adds a copy of what is chosen. This is also how a built-in instrument
    /// becomes one that can be changed.
    Copy,
    /// Takes what is chosen out.
    Delete,
    /// Adds a part to the instrument, or takes it out.
    Part(Part),
    /// Gives the wave that is shown a shape.
    Shape(Shape),
    /// Adds a wave after the one that is shown.
    AddWave,
    /// Takes the wave that is shown out.
    RemoveWave,
    /// Changes the tracks of the song.
    Track(TrackAction),
    /// Changes notes of the track that is edited.
    Notes(NoteAction),
    /// Gives the track the instrument in a row of the list of them.
    Play(usize),
}

/// What a view shows of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The settings of an operator.
    Operator(usize),
    /// A wave of an instrument.
    Wave(usize),
    /// Another track, to edit it.
    Track(usize),
    /// A track is heard no more, or again.
    Mute(usize),
    /// Only this track is heard, with others that say so.
    Solo(usize),
    /// The list of instruments for the track, or the notes again.
    Instruments,
    /// Whether keys of the piano write notes.
    StepEntry,
    /// What is this many notches of the wheel further down.
    Scroll(i32),
}
