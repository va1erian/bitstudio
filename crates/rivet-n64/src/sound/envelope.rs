//! The envelopes of `runtime/sound.s`: a note begins at once, falls to a level, and goes on
//! falling from there more slowly, or not at all. It falls by so many decibels a second.

use super::{CHUNK, RATE};

/// The seconds in which a level falls by 20 decibels with the quickest of its speeds, how
/// many of those there are, and how many of them it takes until one is half as fast.
const QUICKEST: f64 = 0.003;
const SPEEDS: u8 = 30;
const UNTIL_HALF: f64 = 2.0;
/// Those that a note may have at first: up to about a second and a half.
const FIRST_SPEEDS: u8 = 19;
/// The levels it may fall to, in steps of 2 decibels, of which the last is as good as silent.
const TURNS: u8 = 24;

/// The seconds in which it falls by 20 decibels.
fn seconds(speed: u8) -> f64 {
    QUICKEST * (f64::from(speed) / UNTIL_HALF).exp2()
}

/// What is left of a level after some seconds.
fn left(speed: u8, time: f64) -> f64 {
    10f64.powf(-time / seconds(speed))
}

/// What is taken of a level for each [`CHUNK`] of samples, of 2^32.
pub(super) fn fall(speed: u8) -> u32 {
    let time = CHUNK as f64 / RATE;
    ((1.0 - left(speed, time)) * 2f64.powi(32)).round() as u32
}

/// The settings of a voice's envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Envelope {
    /// How fast it falls to where it turns,
    first: u8,
    /// how many times 2 decibels below the full level that is,
    turn: u8,
    /// and how it goes on falling from there, if it does.
    then: Option<u8>,
}

impl Envelope {
    fn turn(self) -> f64 {
        10f64.powf(-f64::from(self.turn) / 10.0)
    }

    /// What is taken for each chunk at first, of 2^32, the level where that ends, of 2^31,
    /// and what is taken from there on.
    pub(super) fn words(self) -> [u32; 3] {
        let turn = (self.turn() * f64::from(i32::MAX)) as u32;
        [fall(self.first), turn, self.then.map_or(0, fall)]
    }
}

impl rivet_record::Envelope for Envelope {
    const HELD: Envelope = Envelope {
        first: 0,
        turn: 0,
        then: None,
    };

    fn level(self, time: f64) -> f64 {
        let turned = seconds(self.first) * f64::from(self.turn) / 10.0;
        if time < turned {
            return left(self.first, time);
        }
        let after = self.then.map_or(1.0, |speed| left(speed, time - turned));
        self.turn() * after
    }

    fn all() -> impl Iterator<Item = Envelope> {
        let ends = || (0..SPEEDS).map(Some).chain([None]);
        // One that does not fall at first does so at any speed.
        let turns = (1..TURNS).flat_map(|turn| (0..FIRST_SPEEDS).map(move |first| (first, turn)));
        let all = [(0, 0)].into_iter().chain(turns);
        all.flat_map(move |(first, turn)| ends().map(move |then| Envelope { first, turn, then }))
    }
}

/// The speed with which a note falls by 20 decibels in so many seconds, about.
pub(super) fn release(time: f64) -> u8 {
    let speed = (time.max(QUICKEST) / QUICKEST).log2() * UNTIL_HALF;
    (speed.round() as u8).min(SPEEDS - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_record::Envelope as _;

    #[test]
    fn held_notes_stay_and_released_ones_end_in_time() {
        assert_eq!(Envelope::HELD.level(100.0), 1.0);
        assert_eq!(Envelope::HELD.words()[1..], [i32::MAX as u32, 0]);
        let time = seconds(release(0.3));
        assert!((0.25..0.36).contains(&time), "{time}");
        assert_eq!([release(0.0), release(1e9)], [0, SPEEDS - 1]);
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

    /// The console multiplies chunk by chunk, and comes to the same.
    #[test]
    fn chunks_make_the_same_fall() {
        for speed in [0, 7, SPEEDS - 1] {
            let mut level = u64::from(i32::MAX as u32);
            for _ in 0..100 {
                level -= (level * u64::from(fall(speed))) >> 32;
            }
            let wanted = left(speed, 100.0 * CHUNK as f64 / RATE);
            let level = level as f64 / f64::from(i32::MAX);
            assert!((level - wanted).abs() < 1e-4, "{level} and {wanted}");
        }
    }
}
