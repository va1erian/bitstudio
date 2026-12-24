//! Songs and effects, seen and heard.
//!
//! - [`Book`] is what the sources of a project say about them. It has no
//!   widgets and stores nothing of its own: the text is the only place where a
//!   song is kept.
//! - [`text`] changes what the sources say, a word at a time.
//! - [`Preview`] plays one of them on every machine at once. What is heard is
//!   always a program that runs on the machine, never a synthesizer beside it.
//! - [`SoundView`] shows them in a host's window.

mod model;
mod preview;
pub mod text;
mod view;

pub use model::{
    Book, Fm, Instrument, KEYS, Kind, LOWEST_KEY, Lane, Limit, Mark, OPERATORS, Origin, Piece,
    Problems, Roll, Script, Step, Switch, TRACK, Track, Value, Voice, Wave, builtin, limits,
};
pub use preview::{Levels, Machines, News, Preview, Progress, Request};
pub use view::{
    Action, Entry, Look, NoteAction, Outcome, Part, Question, Shape, SoundMsg, SoundView, Struck,
    TrackAction,
};
