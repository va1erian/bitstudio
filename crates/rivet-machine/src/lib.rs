//! Machines a Rivet game runs on, and ways to run them.

#[cfg(feature = "audio")]
pub mod audio;
pub mod headless;
mod image;
pub mod keys;
pub mod pace;
mod pad;
pub mod script;
mod wav;
#[cfg(feature = "window")]
pub mod window;

pub use image::{encode_png, picture_png};
pub use pad::{Button, Pad};
pub use wav::wav_bytes;

/// The sample rate of [`Machine::take_audio`].
pub const SAMPLE_RATE: u32 = 48_000;

/// Why a machine stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineError(pub String);

impl std::fmt::Display for MachineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MachineError {}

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

    /// The last picture: `width * height` RGBA pixels, row by row.
    fn picture(&self) -> &[u8];

    /// Moves the sound produced since the last call to the end of `out`:
    /// left and right samples in -1..=1 at [`SAMPLE_RATE`].
    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>);

    /// Moves the lines the program logged since the last call out of the
    /// machine. Consoles log nothing.
    fn take_log(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Starts the program again from power on.
    fn reset(&mut self);
}
