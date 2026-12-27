//! The envelopes of the sound processor, and the one that comes nearest to how
//! the loudness of an FM note develops.
//!
//! Both fall by so many decibels a second, first quickly and then slowly, so
//! they fit well (fullsnes, "SNES APU DSP ADSR/Gain Envelope"; jgenesis
//! snes-core/src/apu/dsp.rs, `clock_envelope`).

use std::sync::LazyLock;

/// The samples of the DSP per second.
pub(super) const DSP_RATE: f64 = 32_000.0;
/// The loudest an envelope is.
const FULL: u16 = 0x7FF;
/// What is this much quieter than the loudest is as good as silent, in decibels.
const FLOOR: f64 = -48.0;
/// How much louder a recording may be than its note, in decibels.
pub(super) const ROOM: f64 = 3.0;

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

pub(super) fn decibels(level: f64) -> f64 {
    20.0 * level.max(1e-9).log10()
}

/// The settings of a voice's envelope. Notes start at once: how they swell is
/// part of the recording.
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
    /// Always as loud.
    pub(crate) const HELD: Envelope = Envelope {
        decay: 7,
        sustain: 7,
        fade: 0,
    };

    /// The registers `ADSR1` and `ADSR2`.
    pub(crate) fn registers(self) -> [u8; 2] {
        [0x80 | self.decay << 4 | 15, self.sustain << 5 | self.fade]
    }

    /// The level some seconds after the start of a note, 0 to 1.
    pub(super) fn level(self, seconds: f64) -> f64 {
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

    /// Every envelope there is.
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

    /// The envelope nearest to `loudness`, pairs of a time and a level. Up to
    /// `free` the recording makes up for what it lacks, if that is not too much,
    /// and from there on it is as loud as it was then.
    pub(super) fn nearest(loudness: &[(f64, f64)], free: f64) -> Envelope {
        let wanted = below_loudest(loudness);
        let start = (Envelope::HELD, f64::INFINITY);
        let (best, _) = Envelope::all().fold(start, |best, envelope| {
            let nearer = envelope.distance(&wanted, free, best.1);
            nearer.map_or(best, |distance| (envelope, distance))
        });
        best
    }

    /// How far it is from `wanted`, or nothing once that is no less than `limit`: most
    /// are so from the first times on.
    fn distance(self, wanted: &[(f64, f64)], free: f64, limit: f64) -> Option<f64> {
        let own = |time| decibels(self.level(time)).max(FLOOR);
        let turn = wanted.partition_point(|w| w.0 < free).min(wanted.len() - 1);
        let gain = wanted[turn].1 - own(wanted[turn].0);
        let error = |(at, (time, level)): (usize, &(f64, f64))| {
            let lacks = level - own(*time);
            let off = if at < turn {
                (lacks - ROOM).max(0.0)
            } else {
                lacks - gain
            };
            // What is quiet matters less.
            off * off * 10f64.powf(level / 40.0)
        };
        let mut errors = wanted.iter().enumerate().map(error);
        let sum = errors.try_fold(0.0, |sum, error| {
            let sum = sum + error;
            (sum < limit).then_some(sum)
        })?;
        let distance = sum + 100.0 * (gain - ROOM).max(0.0).powi(2);
        (distance < limit).then_some(distance)
    }
}

/// Times and levels with the levels in decibels, of which 0 is the loudest.
fn below_loudest(loudness: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let loudest = loudness.iter().fold(1e-9, |max: f64, l| max.max(l.1));
    let below = |(time, level): &(f64, f64)| (*time, decibels(level / loudest).max(FLOOR));
    loudness.iter().map(below).collect()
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

    #[test]
    fn an_envelope_is_nearest_to_itself() {
        let own = Envelope {
            decay: 2,
            sustain: 3,
            fade: 14,
        };
        let times = (0..200).map(|i| f64::from(i) * 0.01);
        let loudness: Vec<(f64, f64)> = times.map(|t| (t, 500.0 * own.level(t))).collect();
        assert_eq!(Envelope::nearest(&loudness, 0.1), own);
    }

    #[test]
    fn giving_up_early_finds_the_same_envelope() {
        // Swelling, falling in two parts, and none that the chip has.
        let shapes: [fn(f64) -> f64; 3] = [
            |t| (-0.5 * t).exp() * (8.0 * t).min(1.0),
            |t| 0.7 * (-9.0 * t).exp() + 0.3 * (-0.4 * t).exp(),
            |t| 0.6 + 0.4 * (7.0 * t).sin(),
        ];
        for (shape, free) in shapes.iter().flat_map(|s| [(s, 0.03), (s, 0.3)]) {
            let times = (0..100).map(|i| f64::from(i) * 0.015);
            let loudness: Vec<(f64, f64)> = times.map(|t| (t, shape(t))).collect();
            let wanted = below_loudest(&loudness);
            let distance = |e: &Envelope| e.distance(&wanted, free, f64::INFINITY);
            let nearest = Envelope::all().min_by(|a, b| {
                let [a, b] = [a, b].map(|e| distance(e).expect("no limit"));
                a.total_cmp(&b)
            });
            assert_eq!(Some(Envelope::nearest(&loudness, free)), nearest);
        }
    }

    #[test]
    fn held_notes_stay_and_released_ones_end_in_time() {
        assert_eq!(Envelope::HELD.level(0.0), Envelope::HELD.level(100.0));
        let rate = usize::from(release(0.3) & 31);
        let seconds = steps_to(FULL / 10) as f64 * PERIODS[rate] / DSP_RATE;
        assert!((0.25..0.36).contains(&seconds), "{seconds}");
    }
}
