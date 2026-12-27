//! Recorded sound on its way into a game.
//!
//! - [`Font`] reads a SoundFont, of any size, and [`Font::note`] plays one of its
//!   notes into a [`Wave`] that is short enough for a cartridge.
//! - [`Wave`] is a WAV file, with the note it was recorded at and the part of it
//!   that repeats. This is what a project keeps, whatever it came from.
//! - [`fit`] brings the recording of an instrument to the rate at which a machine
//!   plays it, so that each backend only has to encode it.

mod bytes;
mod fit;
mod font;
mod repeat;
mod sinc;
mod wav;

pub use fit::{Fitted, Plan, fit, heard_rate, plan};
pub use font::{Cut, Font, Note, Preset};
pub use sinc::at;
pub use wav::Wave;

/// Why a file cannot be used, or a note not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Problem {}

impl From<&str> for Problem {
    fn from(message: &str) -> Problem {
        Problem(message.into())
    }
}

impl From<std::io::Error> for Problem {
    fn from(error: std::io::Error) -> Problem {
        Problem(format!("cannot read the file: {error}"))
    }
}
