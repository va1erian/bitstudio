//! Noise, brighter for higher notes.

use rivet_fm::RATE;

/// MIDI note 127, times 16.
const MAX_PITCH: u16 = 127 * 16;
/// The noise generator's clock, as a multiple of the pitch's frequency.
const CLOCKS_PER_CYCLE: f64 = 32.0;
/// Its level, which is as loud beside the FM voices as on a Mega Drive.
const LEVEL: f32 = 0.4;

/// A shift register of 15 bits.
pub(super) struct Noise {
    bits: u16,
    /// Clocks per sample.
    step: f64,
    /// The fraction of a clock accumulated.
    clock: f64,
}

impl Noise {
    pub(super) fn new() -> Noise {
        Noise {
            bits: 1,
            step: 0.0,
            clock: 0.0,
        }
    }

    pub(super) fn tune(&mut self, pitch: u16) {
        let note = f64::from(pitch.min(MAX_PITCH)) / 16.0;
        self.step = 440.0 * ((note - 69.0) / 12.0).exp2() / RATE * CLOCKS_PER_CYCLE;
    }

    /// The next sample, averaged over the clocks that fall within it.
    pub(super) fn sample(&mut self) -> f32 {
        self.clock += self.step;
        let clocks = self.clock as u32;
        self.clock -= f64::from(clocks);
        if clocks == 0 {
            return self.output();
        }
        let mut sum = 0.0;
        for _ in 0..clocks {
            let bit = (self.bits ^ (self.bits >> 1)) & 1;
            self.bits = (self.bits >> 1) | (bit << 14);
            sum += self.output();
        }
        sum / clocks as f32
    }

    fn output(&self) -> f32 {
        if self.bits & 1 == 0 { LEVEL } else { -LEVEL }
    }
}
