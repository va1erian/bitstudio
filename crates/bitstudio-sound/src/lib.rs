//! Songs and effects, seen and heard.
//!
//! - [`Book`] is what the sources of a project say about them. It has no
//!   widgets and stores nothing of its own: the text is the only place where a
//!   song is kept.
//! - [`text`] changes what the sources say, a word at a time.
//! - [`Preview`] plays one of them on every machine at once. What is heard is
//!   always a program that runs on the machine, never a synthesizer beside it.
//! - [`SoundView`] shows them in a host's window.
//! - [`WaveView`] previews a WAV file, and [`Playback`] lets it be heard.

mod model;
mod preview;
pub mod text;
mod view;
mod wave;

pub use model::{
    Book, Fm, Instrument, KEYS, Kind, LOWEST_KEY, Lane, Limit, Mark, OPERATORS, Origin, Piece,
    Problems, Recorded, Recordings, Roll, Script, Step, Switch, TRACK, Track, Value, Voice,
    builtin, limits,
};
pub use preview::{Levels, Machines, News, Preview, Progress, Request};
#[cfg(target_arch = "wasm32")]
pub use preview::{ROLE, role};
pub use view::{
    Action, Entry, Look, NoteAction, Outcome, Question, SoundMsg, SoundView, Struck, TrackAction,
};
pub use wave::{Clip, Playback, Position, WaveMsg, WaveView};
