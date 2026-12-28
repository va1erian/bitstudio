//! Sound output: a device on a PC, and the page's speakers from a web page.

#[cfg(not(target_arch = "wasm32"))]
mod device;
#[cfg(not(target_arch = "wasm32"))]
mod queue;
#[cfg(not(target_arch = "wasm32"))]
mod resample;
#[cfg(target_arch = "wasm32")]
mod web;

use crate::SAMPLE_RATE;
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
pub use device::Audio;
#[cfg(target_arch = "wasm32")]
pub use web::{Audio, on_open};

/// How much sound waits in the queue of a game.
const USUAL: Duration = Duration::from_millis(50);
/// The most that can be asked to wait.
const LONGEST: Duration = Duration::from_millis(200);

fn samples(length: Duration) -> usize {
    (length.min(LONGEST).as_secs_f64() * f64::from(SAMPLE_RATE)) as usize
}
