//! The envelopes of the sound chip (psx-spx, `soundprocessingunitspu.md`, "SPU Volume and
//! ADSR Generator"; starpsx `core/src/spu/envelope.rs`).
//!
//! They and FM notes fall by so many decibels a second, first quickly and then slowly, so
//! they fit well.

use std::sync::LazyLock;

use super::RATE;

/// The loudest an envelope is.
const FULL: u16 = 0x7FFF;
/// The shift from which on a step stays the same and comes the more seldom.
const SELDOM: u8 = 11;
/// What the slowest shift and step make together: none at all.
const NEVER: u16 = 0x1FC0;
/// Of a fall while a note is held, or once it is let go: so many decibels a second, and not
/// always as much.
const FADES: u16 = 0xC000;
const RELEASES: u8 = 0x20;

/// How fast the level falls after the first part of a note. The two bits of the step leave
/// a choice between 8, 7, 6 and 5; half of them are near enough.
const STEPS: [(u16, i32); 2] = [(0, 8), (2, 6)];
/// The shifts that make a difference one hears: the quickest falls by 20 decibels in 3
/// milliseconds, and the slowest in almost a minute.
const DECAYS: std::ops::Range<u8> = 5..16;
const HELD_SHIFTS: std::ops::Range<u8> = 5..20;

/// The levels that a falling envelope goes through, for each of [`STEPS`] and each shift up
/// to [`SELDOM`].
static FALLS: LazyLock<Vec<Vec<u16>>> = LazyLock::new(|| {
    let all = STEPS.iter().flat_map(|(_, step)| {
        (0..=SELDOM).map(move |shift| levels(i32::from(FULL), step << (SELDOM - shift)))
    });
    all.collect()
});

fn levels(full: i32, step: i32) -> Vec<u16> {
    let next = |level: &i32| (*level > 0).then(|| (level + ((-step * level) >> 15)).max(0));
    let all = std::iter::successors(Some(full), next);
    all.map(|level| level as u16).collect()
}

/// A fall with one of [`STEPS`] and a shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fall {
    step: usize,
    shift: u8,
}

impl Fall {
    fn levels(self) -> &'static [u16] {
        let shift = usize::from(self.shift.min(SELDOM));
        &FALLS[self.step * (usize::from(SELDOM) + 1) + shift]
    }

    /// The samples between two steps.
    fn period(self) -> f64 {
        f64::from(1u32 << self.shift.saturating_sub(SELDOM))
    }

    /// The steps it takes to be no louder than `level`.
    fn steps_to(self, level: u16) -> usize {
        self.levels().partition_point(|above| *above > level)
    }
}

/// The settings of a voice's envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Envelope {
    /// The shift with which it falls to `sustain`.
    decay: u8,
    /// Where it falls to, in sixteenths of the full level less one, 0..=15.
    sustain: u8,
    /// How it goes on falling from there, if it does.
    fade: Option<Fall>,
}

impl Envelope {
    /// The registers `ADSR1` and `ADSR2`, of which the second also has how a note falls
    /// once it is let go.
    pub(super) fn registers(self, release: u8) -> [u16; 2] {
        // A note begins at once: three samples to the full level.
        let first = u16::from(self.decay) << 4 | u16::from(self.sustain);
        let fade = self.fade.map_or(NEVER, |fall| {
            u16::from(fall.shift) << 8 | STEPS[fall.step].0 << 6
        });
        [first, FADES | fade | u16::from(release)]
    }

    fn turn(self) -> u16 {
        ((u16::from(self.sustain) + 1) * 0x800).min(FULL)
    }
}

impl rivet_record::Envelope for Envelope {
    const HELD: Envelope = Envelope {
        decay: 15,
        sustain: 15,
        fade: None,
    };

    fn level(self, seconds: f64) -> f64 {
        let sample = seconds * RATE;
        let decay = Fall {
            step: 0,
            shift: self.decay,
        };
        let turn = self.turn();
        let turned = decay.steps_to(turn) as f64 * decay.period();
        let level = if sample < turned {
            decay.levels()[(sample / decay.period()) as usize]
        } else if let Some(fade) = self.fade {
            let steps = fade.steps_to(turn) + ((sample - turned) / fade.period()) as usize;
            fade.levels().get(steps).copied().unwrap_or(0)
        } else {
            turn
        };
        f64::from(level) / f64::from(FULL)
    }

    fn all() -> impl Iterator<Item = Envelope> {
        let shifts = (0..STEPS.len()).flat_map(|step| HELD_SHIFTS.map(move |s| (step, s)));
        let falls = shifts.map(|(step, shift)| Some(Fall { step, shift }));
        let fades: Vec<Option<Fall>> = falls.chain([None]).collect();
        let turns = DECAYS.flat_map(|decay| (0..16).map(move |sustain| (decay, sustain)));
        turns.flat_map(move |(decay, sustain)| {
            fades.clone().into_iter().map(move |fade| Envelope {
                decay,
                sustain,
                fade,
            })
        })
    }
}

/// How a note falls by 20 decibels in `seconds`, as the lowest bits of `ADSR2`.
pub(super) fn release(seconds: f64) -> u8 {
    let off = |shift: &u8| {
        let fall = Fall {
            step: 0,
            shift: *shift,
        };
        let lasts = fall.steps_to(FULL / 10) as f64 * fall.period() / RATE;
        (seconds / lasts).ln().abs()
    };
    let shift = (0..31).min_by(|a, b| off(a).total_cmp(&off(b)));
    RELEASES | shift.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_record::Envelope as _;

    #[test]
    fn held_notes_stay_and_released_ones_end_in_time() {
        assert_eq!(Envelope::HELD.level(0.0), 1.0);
        assert_eq!(Envelope::HELD.level(100.0), 1.0);
        let fall = Fall {
            step: 0,
            shift: release(0.3) & 31,
        };
        let seconds = fall.steps_to(FULL / 10) as f64 * fall.period() / RATE;
        assert!((0.2..0.45).contains(&seconds), "{seconds}");
    }

    #[test]
    fn a_level_never_rises() {
        for envelope in Envelope::all().step_by(97) {
            let levels: Vec<f64> = (0..200)
                .map(|i| envelope.level(f64::from(i) * 0.01))
                .collect();
            assert!(levels.is_sorted_by(|a, b| a >= b), "{envelope:?}");
        }
    }

    #[test]
    fn the_registers_have_the_bits_of_the_document() {
        let envelope = Envelope {
            decay: 9,
            sustain: 4,
            fade: Some(Fall { step: 1, shift: 14 }),
        };
        assert_eq!(envelope.registers(0x2A), [0x0094, 0xCEAA]);
        assert_eq!(Envelope::HELD.registers(0x20), [0x00FF, 0xDFE0]);
    }
}
