//! Bringing a note to the rate of its recording.
//!
//! The sound processor draws a soft curve through the samples, which takes away
//! up to 17 decibels from the highest tones a recording can hold. They are made as
//! much louder in it.

use std::f64::consts::PI;
use std::sync::LazyLock;

/// The samples on either side that one of another rate is made of.
const REACH: usize = 10;
/// The places between two samples at which the curve below is known.
const PLACES: usize = 64;
/// The most a tone is made louder.
const MOST: f64 = 4.0;

/// Every sixteenth weight of the interpolation, of 2048, from two samples away to
/// where a sample is (jgenesis snes-core/src/apu/dsp/tables.rs, `GAUSSIAN`; also
/// fullsnes, "SNES APU DSP BRR Pitch").
const WEIGHTS: [f64; 33] = [
    0.0, 1.0, 2.0, 6.0, 11.0, 18.0, 28.0, 41.0, 58.0, 78.0, 104.0, 134.0, 171.0, 212.0, 260.0,
    314.0, 374.0, 439.0, 508.0, 582.0, 659.0, 737.0, 816.0, 894.0, 969.0, 1040.0, 1106.0, 1164.0,
    1213.0, 1253.0, 1282.0, 1299.0, 1305.0,
];

/// What the interpolation leaves of a tone with so many periods per sample.
fn left(frequency: f64) -> f64 {
    // The middle weight has no other side.
    let sides = |at: usize| if at == 32 { 1.0 } else { 2.0 };
    let whole: f64 = (0..=32).map(|at| sides(at) * WEIGHTS[at]).sum();
    let part = |at: usize| {
        let distance = (32 - at) as f64 / 16.0;
        sides(at) * WEIGHTS[at] * (2.0 * PI * frequency * distance).cos()
    };
    (0..=32).map(part).sum::<f64>() / whole
}

/// The part a sample has in one some distance away, in samples of the recording:
/// all tones below half its rate, louder as said above.
static CURVE: LazyLock<Vec<f64>> = LazyLock::new(|| {
    const TONES: usize = 256;
    let tones: Vec<(f64, f64)> = (0..TONES)
        .map(|tone| (tone as f64 + 0.5) / (2 * TONES) as f64)
        .map(|frequency| (frequency, (1.0 / left(frequency)).min(MOST)))
        .collect();
    let at = |place: usize| {
        let distance = place as f64 / PLACES as f64;
        let waves = tones
            .iter()
            .map(|(f, gain)| gain * (2.0 * PI * f * distance).cos());
        let window = (PI * distance / (2 * REACH) as f64).cos().powi(2);
        waves.sum::<f64>() / TONES as f64 * window
    };
    (0..=REACH * PLACES).map(at).collect()
});

/// The sample at `place`, where one at another rate falls that has `ratio` of
/// these for each of its own.
pub(super) fn at(samples: &[f64], place: f64, ratio: f64) -> f64 {
    let reach = REACH as f64 * ratio;
    let from = (place - reach).ceil().max(0.0) as usize;
    let to = ((place + reach) as usize + 1).min(samples.len());
    let part = |at: usize| {
        let spot = (at as f64 - place).abs() / ratio * PLACES as f64;
        let near = spot as usize;
        let (a, b) = (
            CURVE[near.min(REACH * PLACES)],
            CURVE[(near + 1).min(REACH * PLACES)],
        );
        samples[at] * (a + (b - a) * spot.fract())
    };
    (from.min(to)..to).map(part).sum::<f64>() / ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_get_louder_by_what_the_interpolation_takes() {
        let ratio = 3.3;
        for frequency in [0.02, 0.2, 0.35] {
            let tone: Vec<f64> = (0..4000)
                .map(|i| (2.0 * PI * frequency / ratio * f64::from(i)).sin())
                .collect();
            let made = (200..900).map(|i| at(&tone, f64::from(i) * ratio, ratio));
            let power = made.map(|s| s * s).sum::<f64>() / 700.0;
            let heard = (2.0 * power).sqrt() * left(frequency);
            assert!((heard - 1.0).abs() < 0.05, "{frequency}: {heard}");
        }
    }
}
