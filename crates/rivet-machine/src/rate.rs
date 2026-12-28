//! From the rate of a sound chip to that of the sound card.

use std::f64::consts::PI;

use crate::SAMPLE_RATE;

/// The samples that each of ours is made of, and the places between two of them
/// that are told apart.
const TAPS: usize = 16;
const PLACES: usize = 256;

/// Makes samples at [`SAMPLE_RATE`] from those of a chip, which it pulls. Each is for the
/// left and the right.
///
/// Drawing lines between the samples would mix false tones into bright sounds;
/// a windowed sinc has almost none.
pub struct Resampler {
    /// Samples of the chip per one of ours.
    step: f64,
    weights: Vec<[f32; TAPS]>,
    /// Where the next one lies, after the middle of `recent`.
    position: f64,
    /// The latest of the chip's, the oldest at `next`.
    recent: [[f32; 2]; TAPS],
    next: usize,
}

fn weights(place: usize, step: f64) -> [f32; TAPS] {
    let shift = place as f64 / PLACES as f64;
    // A chip that is slower than we are has no tones that must go.
    let narrow = step.max(1.0);
    let raw = std::array::from_fn::<f64, TAPS, _>(|tap| {
        let distance = tap as f64 - (TAPS / 2 - 1) as f64 - shift;
        let angle = PI * distance / narrow;
        let sinc = if angle == 0.0 {
            1.0
        } else {
            angle.sin() / angle
        };
        let window = (PI * distance / TAPS as f64).cos().powi(2);
        sinc * window
    });
    let sum: f64 = raw.iter().sum();
    raw.map(|weight| (weight / sum) as f32)
}

impl Resampler {
    /// One for a chip that makes `rate` samples in a second.
    pub fn new(rate: f64) -> Resampler {
        let step = rate / f64::from(SAMPLE_RATE);
        Resampler {
            step,
            weights: (0..PLACES).map(|place| weights(place, step)).collect(),
            position: step,
            recent: [[0.0; 2]; TAPS],
            next: 0,
        }
    }

    /// The next sample, or `None` once the source has none. It goes on when the source does.
    pub fn next(&mut self, source: &mut impl FnMut() -> Option<[f32; 2]>) -> Option<[f32; 2]> {
        while self.position >= 1.0 {
            self.recent[self.next] = source()?;
            self.position -= 1.0;
            self.next = (self.next + 1) % TAPS;
        }
        let place = (self.position * PLACES as f64) as usize;
        self.position += self.step;
        let (newer, older) = self.recent.split_at(self.next);
        let recent = older.iter().chain(newer);
        let weights = &self.weights[place.min(PLACES - 1)];
        let weighed = recent.zip(weights);
        Some(weighed.fold([0.0; 2], |[left, right], (sides, weight)| {
            [left + sides[0] * weight, right + sides[1] * weight]
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone of 1000 Hz on the left alone, given in frames as an emulator does.
    fn resampled(rate: f64) -> Vec<[f32; 2]> {
        let mut resampler = Resampler::new(rate);
        let tone = |i: usize| [(i as f64 / rate * 1000.0 * 2.0 * PI).sin() as f32, 0.0];
        let all: Vec<[f32; 2]> = (0..rate as usize / 10).map(tone).collect();
        let mut out = Vec::new();
        for frame in all.chunks(rate as usize / 60) {
            let mut frame = frame.iter().copied();
            while let Some(sample) = resampler.next(&mut || frame.next()) {
                out.push(sample);
            }
        }
        out
    }

    #[test]
    fn a_tone_stays_what_it_is() {
        for rate in [44_100.0, 53_267.0] {
            let out = resampled(rate);
            assert!(out.len().abs_diff(4800) < 20, "{}", out.len());
            assert!(out.iter().all(|[_, right]| *right == 0.0));
            let turns = out[100..]
                .windows(2)
                .filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0);
            let turns = turns.count();
            assert!(turns.abs_diff(98) <= 1, "{turns} at {rate}");
            let loudest = out[100..].iter().fold(0.0f32, |most, s| most.max(s[0]));
            assert!((0.98..1.02).contains(&loudest), "{loudest}");
        }
    }
}
