//! From the rate of the FM chip to that of the sound card.

use std::f64::consts::PI;
use std::sync::LazyLock;

use rivet_fm::RATE;
use rivet_machine::SAMPLE_RATE;

/// The samples that each of ours is made of, and the places between two of them
/// that are told apart.
const TAPS: usize = 16;
const PLACES: usize = 256;
/// Samples of the chip per one of ours.
const STEP: f64 = RATE / SAMPLE_RATE as f64;

static WEIGHTS: LazyLock<Vec<[f32; TAPS]>> = LazyLock::new(|| (0..PLACES).map(weights).collect());

/// Makes our samples from the chip's, which it pulls.
/// Drawing lines between the samples would mix false tones into bright sounds;
/// a windowed sinc has almost none.
pub(super) struct Resampler {
    /// Where the next one lies, after the middle of `recent`.
    position: f64,
    /// The latest of the chip's, the oldest at `next`.
    recent: [f32; TAPS],
    next: usize,
}

fn weights(place: usize) -> [f32; TAPS] {
    let shift = place as f64 / PLACES as f64;
    let raw = std::array::from_fn::<f64, TAPS, _>(|tap| {
        let distance = tap as f64 - (TAPS / 2 - 1) as f64 - shift;
        let angle = PI * distance / STEP;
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
    pub(super) fn new() -> Resampler {
        Resampler {
            position: 0.0,
            recent: [0.0; TAPS],
            next: 0,
        }
    }

    pub(super) fn next(&mut self, source: &mut impl FnMut() -> f32) -> f32 {
        self.position += STEP;
        while self.position >= 1.0 {
            self.position -= 1.0;
            self.recent[self.next] = source();
            self.next = (self.next + 1) % TAPS;
        }
        let place = (self.position * PLACES as f64) as usize;
        let (newer, older) = self.recent.split_at(self.next);
        let recent = older.iter().chain(newer);
        let weights = &WEIGHTS[place.min(PLACES - 1)];
        recent.zip(weights).map(|(s, w)| s * w).sum()
    }
}
