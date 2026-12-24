//! The FM voices of the Mega Drive in software.
//!
//! An instrument is written once, in the terms of the YM2612. The Mega Drive has
//! that chip; the PC plays a [`Voice`] as it goes, and the Super Nintendo gets
//! recordings of one, made when the program is built.
//!
//! The arithmetic is the chip's, in whole numbers, as jgenesis has it
//! (genesis-components/src/ym2612.rs and the files beside it). What Rivet's
//! instruments do not use is left out: the slow oscillator, the envelopes that
//! repeat, and the output's coarse steps.

mod envelope;
mod filter;
mod phase;
mod voice;

pub use filter::LowPass;
pub use phase::{LAST_PITCH, f_number, hertz};
pub use voice::{LOUDEST, Voice};

/// The 68000 and YM2612 clock of an NTSC console: the 53.693175 MHz master
/// clock divided by 7 (jgenesis genesis-core/src/timing.rs).
pub const CLOCK: f64 = 53_693_175.0 / 7.0;

/// The samples of the chip per second: one every 144 clocks (YM2612 manual,
/// "Frequency Setting").
pub const RATE: f64 = CLOCK / 144.0;
