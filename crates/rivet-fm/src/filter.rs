//! What the console does to the sound of its chips on the way out.

use crate::RATE;

/// Where the output of the first Mega Drive begins to fall, in hertz: a resistor
/// and a capacitor (jgenesis config/genesis-config/src/lib.rs,
/// `MODEL_1_VA2_LPF_CUTOFF`).
const CUTOFF: f64 = 3390.0;

/// That fall, for samples at [`RATE`]. Bright sounds owe their softness to it.
#[derive(Clone, Copy, Debug)]
pub struct LowPass {
    gain: f64,
    before: f64,
    output: f64,
}

impl Default for LowPass {
    fn default() -> LowPass {
        let bend = (std::f64::consts::PI * CUTOFF / RATE).tan();
        LowPass {
            gain: bend / (1.0 + bend),
            before: 0.0,
            output: 0.0,
        }
    }
}

impl LowPass {
    /// What comes out for the next sample.
    pub fn next(&mut self, sample: f64) -> f64 {
        let fall = 1.0 - 2.0 * self.gain;
        self.output = self.gain * (sample + self.before) + fall * self.output;
        self.before = sample;
        self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_tones_are_quieter() {
        let peak = |hertz: f64| {
            let mut filter = LowPass::default();
            let tone =
                (0..4000).map(|i| (std::f64::consts::TAU * hertz * f64::from(i) / RATE).sin());
            let heard = tone.map(|s| filter.next(s)).skip(2000);
            heard.fold(0.0, f64::max)
        };
        assert!(peak(100.0) > 0.99);
        // Three decibels at the cutoff, and then six for each octave.
        assert!((peak(CUTOFF) - 0.5f64.sqrt()).abs() < 0.01);
        assert!((0.17..0.27).contains(&peak(4.0 * CUTOFF)));
    }
}
