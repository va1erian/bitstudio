//! Recordings at the rate a machine plays them.

use rivet_mir::instruments::{NoteRange, Sample};

/// The fewest blocks that repeat: with more of them, whole ones are nearer to the rate
/// that is wanted.
const LEAST: f64 = 4.0;
/// The part of a block that may be missing from a whole one.
const NEARLY: f64 = 0.01;

/// A recording at another rate.
#[derive(Clone, Debug)]
pub struct Fitted {
    /// The samples, -1 to 1 as a rule.
    pub samples: Vec<f64>,
    /// Where it goes on from after its last sample, if it repeats.
    pub repeat: Option<usize>,
    /// Samples per second: about what was asked for, and so that what repeats is a
    /// whole number of blocks.
    pub rate: f64,
}

/// How a recording comes out at another rate, known before a sample of it is made.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// How many samples it has.
    pub length: usize,
    /// Where it goes on from after its last sample, if it repeats.
    pub repeat: Option<usize>,
    /// Samples per second, as in [`Fitted`].
    pub rate: f64,
}

/// The rate at which `sample` is to be kept so that its notes are played at about
/// `rate`: exactly at one of the lower notes of `range`, as those get duller and
/// higher ones only shorter. More than it was recorded with would be a waste.
pub fn heard_rate(sample: &Sample, range: NoteRange, rate: f64) -> f64 {
    let note = range.low + (range.high - range.low) / 5 * 2;
    let above = f64::from(note) - f64::from(sample.root);
    (rate / (above / 192.0).exp2()).min(sample.rate.into())
}

/// What [`fit`] makes of `sample` at about `rate` samples per second. What repeats
/// begins and ends with a block of `block` samples, as does the whole.
pub fn plan(sample: &Sample, rate: f64, block: usize) -> Plan {
    let own = f64::from(sample.rate);
    let length = sample.samples.len();
    let cycle = sample.repeat.map(|from| length - from as usize);
    let (rate, repeats) = match cycle {
        Some(cycle) => {
            let blocks = cycle as f64 / own * rate / block as f64;
            // Of a short one there are several, as less than a block cannot repeat.
            let rounds = (LEAST / blocks).ceil();
            // Not more, as `rate` may be all there is room for, unless next to nothing
            // is missing.
            let samples = (blocks * rounds + NEARLY).floor() * block as f64;
            let seconds = cycle as f64 * rounds / own;
            (samples / seconds, samples as usize)
        }
        None => (rate, 0),
    };
    let ratio = own / rate;
    let alone = sample.repeat.map_or(length, |from| from as usize);
    // The beginning may take some of what repeats: it goes round anyway.
    let start = (alone as f64 / ratio / block as f64 - 1e-6).ceil().max(0.0) as usize * block;
    Plan {
        length: start + repeats,
        repeat: cycle.map(|_| start),
        rate,
    }
}

/// Brings `sample` to about `rate` samples per second, as [`plan`] says. `at` makes a
/// sample from those around a place, given how many of them there are for each.
pub fn fit(
    sample: &Sample,
    rate: f64,
    block: usize,
    at: impl Fn(&[f64], f64, f64) -> f64,
) -> Fitted {
    let Plan {
        length,
        repeat,
        rate,
    } = plan(sample, rate, block);
    let ratio = f64::from(sample.rate) / rate;
    let source = unrolled(
        sample,
        (length as f64 * ratio) as usize + 64 * ratio.ceil() as usize,
    );
    let samples = (0..length)
        .map(|place| at(&source, place as f64 * ratio, ratio))
        .collect();
    Fitted {
        samples,
        repeat,
        rate,
    }
}

/// The first `count` samples that are heard, or all if it does not repeat.
fn unrolled(sample: &Sample, count: usize) -> Vec<f64> {
    let value = |s: &i16| f64::from(*s) / 32_768.0;
    let again = sample.repeat.map(|from| &sample.samples[from as usize..]);
    let again = again.into_iter().flat_map(|part| part.iter().cycle());
    let heard = sample.samples.iter().chain(again);
    heard.map(value).take(count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// A sine of 40 samples a period.
    fn sample(length: usize, repeat: Option<u32>) -> Sample {
        let wave = |i: usize| ((i as f64 / 40.0 * TAU).sin() * 20_000.0) as i16;
        Sample {
            samples: (0..length).map(wave).collect(),
            rate: 32_000,
            root: 960,
            repeat,
            release: 8,
        }
    }

    #[test]
    fn what_repeats_goes_round_without_a_step() {
        let fitted = fit(&sample(1000, Some(200)), 13_000.0, 16, crate::at);
        let from = fitted.repeat.expect("it repeats");
        assert_eq!((from % 16, fitted.samples.len() % 16), (0, 0));
        assert!((fitted.rate / 13_000.0 - 1.0).abs() < 0.05);
        // The tone goes on over the border as within.
        let heard: Vec<f64> = [&fitted.samples[from..], &fitted.samples[from..]].concat();
        let wanted = |i: usize| ((from + i) as f64 / fitted.rate * 800.0 * TAU).sin() * 0.61;
        for (i, sample) in heard.iter().enumerate() {
            assert!((sample - wanted(i)).abs() < 0.01, "{i}: {sample}");
        }
    }

    #[test]
    fn the_rate_is_a_limit_whatever_repeats() {
        for cycle in 1..200 {
            let fitted = fit(&sample(1000, Some(1000 - cycle)), 13_000.0, 16, crate::at);
            let rate = fitted.rate;
            assert!(
                (10_000.0..13_000.0 * 1.0026).contains(&rate),
                "{cycle}: {rate}"
            );
        }
    }

    #[test]
    fn one_that_ends_lasts_as_long() {
        let fitted = fit(&sample(3200, None), 8000.0, 1, crate::at);
        assert_eq!((fitted.samples.len(), fitted.repeat), (800, None));
        let short = fit(&sample(1, Some(0)), 8000.0, 16, crate::at);
        assert_eq!(short.samples.len() % 16, 0);
        assert!((short.rate / 8000.0 - 1.0).abs() < 0.3, "{}", short.rate);
    }

    #[test]
    fn the_rate_follows_the_notes_and_never_exceeds_the_recording() {
        let sample = sample(10, None);
        let rate = |note: u16| heard_rate(&sample, NoteRange::of(note), 8000.0);
        assert_eq!((rate(960), rate(960 + 192)), (8000.0, 4000.0));
        assert_eq!(rate(960 - 192 * 3), 32_000.0);
    }
}
