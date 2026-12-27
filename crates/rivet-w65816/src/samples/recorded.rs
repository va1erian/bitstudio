//! Instruments that are recordings already: they only have to be brought to a rate
//! that there is room for.

use rivet_mir::instruments::{NoteRange, Sample};
use rivet_sample::{Fitted, fit, heard_rate, plan};

use super::brr::BLOCK;
use super::envelope::{self, DSP_RATE, Envelope};
use super::note::{Recording, UNCHANGED};
use super::rate;

/// How much faster than its own samples the DSP can play (fullsnes, "SNES APU DSP
/// BRR Pitch").
const FASTEST: f64 = 4.0;

/// The rate of the recording of `sample` with which the notes of `range` are played at
/// about `rate` samples per second.
fn own_rate(sample: &Sample, range: NoteRange, rate: f64) -> f64 {
    let above = (f64::from(range.high) - f64::from(sample.root)) / 192.0;
    let most = DSP_RATE * FASTEST / above.exp2();
    heard_rate(sample, range, rate).min(most)
}

/// Where the silence begins that `length` samples without a loop end with, as something
/// has to repeat: a block of it.
fn silence(length: usize) -> usize {
    length.next_multiple_of(BLOCK)
}

/// The samples that [`record`] makes of the same.
pub(super) fn length(sample: &Sample, range: NoteRange, rate: f64) -> usize {
    let plan = plan(sample, own_rate(sample, range, rate), BLOCK);
    match plan.repeat {
        Some(_) => plan.length,
        None => silence(plan.length) + BLOCK,
    }
}

/// Records `sample` for the notes of `range`, so that they are played at about `rate`
/// samples per second.
pub(super) fn record(sample: &Sample, range: NoteRange, rate: f64) -> Recording {
    let rate = own_rate(sample, range, rate);
    let Fitted {
        samples,
        repeat,
        rate,
    } = fit(sample, rate, BLOCK, rate::at);
    let mut samples: Vec<f32> = samples.into_iter().map(|s| s as f32).collect();
    let repeat = repeat.unwrap_or_else(|| {
        let end = silence(samples.len());
        samples.resize(end + BLOCK, 0.0);
        end
    });
    let place = f64::from(UNCHANGED) + 192.0 * (rate / DSP_RATE).log2();
    Recording {
        samples,
        repeat,
        offset: (place - f64::from(sample.root)).round() as i16,
        envelope: Envelope::HELD,
        release: envelope::release(20.0 / sample.fall()),
    }
}
