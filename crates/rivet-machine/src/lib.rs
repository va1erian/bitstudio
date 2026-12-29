//! Machines a Rivet game runs on, and ways to run them.

use serde::{Deserialize, Serialize};
#[cfg(feature = "audio")]
pub mod audio;
#[cfg(feature = "gamepad")]
pub mod gamepad;
pub mod headless;
mod image;
pub mod keys;
pub mod pace;
mod pad;
mod panorama;
mod players;
mod rate;
pub mod record;
mod saved;
pub mod script;
mod wav;
#[cfg(feature = "window")]
pub mod window;

pub use image::{encode_png, picture_png};
pub use pad::{Button, Pad, Stick};
pub use panorama::Panorama;
pub use players::Players;
pub use rate::Resampler;
pub use saved::{Found, SaveFile};
pub use wav::wav_bytes;

/// The sample rate of [`Machine::take_audio`].
pub const SAMPLE_RATE: u32 = 48_000;

/// Why a machine stopped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineError(pub String);

impl std::fmt::Display for MachineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MachineError {}

/// What a picture lacks of what the program asked for. It is for whoever makes the game: the
/// program goes on as if nothing were missing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lacks {
    /// Faces, letters or pictures for which a frame of a console has no room. The PC may still
    /// show them, as it has room for four times as many.
    pub faces: bool,
    /// Lamps beyond the most that shine at once.
    pub lamps: bool,
    /// A movement that a figure is to play and does not have: it does its first one.
    pub movement: bool,
}

/// What only the processor of a console sees: see [`Machine::look_inside`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inside {
    /// The work memory, in the order of its addresses.
    pub work_ram: Vec<u8>,
    /// Where the stack ends, as the processor counts: above it are the addresses to
    /// which the functions that run now return.
    pub stack: u32,
}

/// A machine that runs one frame (1/60 s) at a time.
pub trait Machine: Send {
    /// The picture size in pixels. It does not change while the machine runs.
    fn size(&self) -> (u32, u32);

    /// Runs one video frame with the two pads held as given.
    ///
    /// # Errors
    ///
    /// When the program failed; the machine must be reset before going on.
    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError>;

    /// Runs a frame that nobody will see or hear, for tests and bots. The program
    /// does what it does in [`Machine::step`], but a machine may leave the
    /// picture as it was and make no sound. The notes then do not move on, so
    /// sound heard afterwards may differ. A machine that cannot leave them out
    /// runs a `step`.
    ///
    /// # Errors
    ///
    /// Those of [`Machine::step`].
    fn step_unseen(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        self.step(pads)
    }

    /// The last picture: `width * height` RGBA pixels, row by row.
    fn picture(&self) -> &[u8];

    /// What the last picture lacks. Machines that cannot tell say nothing.
    fn lacks(&self) -> Lacks {
        Lacks::default()
    }

    /// Moves the sound produced since the last call to the end of `out`:
    /// left and right samples in -1..=1 at [`SAMPLE_RATE`].
    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>);

    /// Moves the lines the program logged since the last call out of the
    /// machine. Cartridge consoles log nothing.
    fn take_log(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Starts the program again from power on. What it saved stays, and
    /// [`Machine::take_save`] then has the last of it.
    fn reset(&mut self);

    /// Puts saved bytes into the machine and starts the program again. Bytes that
    /// are not of the size of its memory count as none.
    fn insert_save(&mut self, _bytes: &[u8]) {}

    /// The memory with what the program saved, if it changed since the last call.
    /// A console may take half a second to hand it over; a reset makes it.
    fn take_save(&mut self) -> Option<Vec<u8>> {
        None
    }

    /// What a console holds between two frames, for tests that know where a build
    /// has its variables and its code. Other machines show nothing.
    fn look_inside(&mut self) -> Option<Inside> {
        None
    }
}
