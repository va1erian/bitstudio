//! The envelopes of the sound processor.
//!
//! They and FM notes fall by so many decibels a second, first quickly and then slowly, so
//! they fit well (fullsnes, "SNES APU DSP ADSR/Gain Envelope"; jgenesis
//! snes-core/src/apu/dsp.rs, `clock_envelope`).

use std::sync::LazyLock;

/// The samples of the DSP per second.
pub(super) const DSP_RATE: f64 = 32_000.0;
/// The loudest an envelope is.
const FULL: u16 = 0x7FF;
/// The samples between two steps of an envelope at each rate; rate 0 never steps
/// (fullsnes, same chapter; jgenesis snes-core/src/apu/dsp/tables.rs,
/// `ENVELOPE_RATE`).
const PERIODS: [f64; 32] = [
    f64::INFINITY,
    2048.0,
    1536.0,
    1280.0,
    1024.0,
    768.0,
    640.0,
    512.0,
    384.0,
    320.0,
    256.0,
    192.0,
    160.0,
    128.0,
    96.0,
    80.0,
    64.0,
    48.0,
    40.0,
    32.0,
    24.0,
    20.0,
    16.0,
    12.0,
    10.0,
    8.0,
    6.0,
    5.0,
    4.0,
    3.0,
    2.0,
    1.0,
];

/// The levels a falling envelope goes through: at each step it loses a 256th.
static FALL: LazyLock<Vec<u16>> = LazyLock::new(|| {
    let next = |level: &u16| (*level > 0).then(|| level - (level.saturating_sub(1) >> 8) - 1);
    std::iter::successors(Some(FULL), next).collect()
});

/// The steps it takes to fall to `level`.
fn steps_to(level: u16) -> usize {
    FALL.partition_point(|above| *above > level)
}

/// The settings of a voice's envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Envelope {
    /// How fast it falls to `sustain`, 0..=7.
    decay: u8,
    /// Where it falls to, in eighths of the full level less one, 0..=7.
    sustain: u8,
    /// How fast it goes on falling from there, 0..=31; 0 holds.
    fade: u8,
}

impl Envelope {
    /// The registers `ADSR1` and `ADSR2`.
    pub(crate) fn registers(self) -> [u8; 2] {
        [0x80 | self.decay << 4 | 15, self.sustain << 5 | self.fade]
    }
}

impl rivet_record::Envelope for Envelope {
    const HELD: Envelope = Envelope {
        decay: 7,
        sustain: 7,
        fade: 0,
    };

    fn level(self, seconds: f64) -> f64 {
        let sample = seconds * DSP_RATE;
        let first = steps_to(u16::from(self.sustain + 1) << 8);
        let decay = PERIODS[usize::from(self.decay * 2 + 16)];
        let turn = first as f64 * decay;
        let steps = if sample < turn {
            sample / decay
        } else {
            first as f64 + (sample - turn) / PERIODS[usize::from(self.fade)]
        };
        let level = FALL.get(steps as usize).copied().unwrap_or(0);
        f64::from(level) / f64::from(FULL)
    }

    fn all() -> impl Iterator<Item = Envelope> {
        let falls = (0..8).flat_map(|decay| (0..8).map(move |sustain| (decay, sustain)));
        falls.flat_map(|(decay, sustain)| {
            (0..32).map(move |fade| Envelope {
                decay,
                sustain,
                fade,
            })
        })
    }
}

/// The `GAIN` register that has a note fall by 20 decibels in `seconds`.
pub(super) fn release(seconds: f64) -> u8 {
    let steps = steps_to(FULL / 10) as f64;
    let off = |rate: &u8| {
        (seconds * DSP_RATE / (steps * PERIODS[usize::from(*rate)]))
            .ln()
            .abs()
    };
    let rate = (1..32).min_by(|a, b| off(a).total_cmp(&off(b)));
    0xA0 | rate.unwrap_or(31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_record::Envelope as _;

    #[test]
    fn held_notes_stay_and_released_ones_end_in_time() {
        assert_eq!(Envelope::HELD.level(0.0), Envelope::HELD.level(100.0));
        let rate = usize::from(release(0.3) & 31);
        let seconds = steps_to(FULL / 10) as f64 * PERIODS[rate] / DSP_RATE;
        assert!((0.25..0.36).contains(&seconds), "{seconds}");
    }
}
