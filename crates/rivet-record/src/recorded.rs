//! Instruments that are recordings already: they only have to be brought to a rate
//! that there is room for.

use rivet_mir::instruments::{NoteRange, Sample};
use rivet_sample::{Fitted, fit, heard_rate, plan};

use crate::rate::Curve;
use crate::{Chip, Envelope, Recording, UNCHANGED};

/// The rate of the recording of `sample` with which the notes of `range` are played at
/// about `rate` samples per second.
fn own_rate<C: Chip>(sample: &Sample, range: NoteRange, rate: f64) -> f64 {
    let above = (f64::from(range.high) - f64::from(sample.root)) / 192.0;
    let most = C::RATE * C::FASTEST / above.exp2();
    heard_rate(sample, range, rate).min(most)
}

/// Where the silence begins that `length` samples without a loop end with, as something
/// has to repeat: a block of it.
fn silence<C: Chip>(length: usize) -> usize {
    length.next_multiple_of(C::BLOCK)
}

/// The samples that [`record`] makes of the same.
pub(super) fn length<C: Chip>(sample: &Sample, range: NoteRange, rate: f64) -> usize {
    let plan = plan(sample, own_rate::<C>(sample, range, rate), C::BLOCK);
    match plan.repeat {
        Some(_) => plan.length,
        None => silence::<C>(plan.length) + C::BLOCK,
    }
}

/// Records `sample` for the notes of `range`, so that they are played at about `rate`
/// samples per second.
pub(super) fn record<C: Chip>(
    sample: &Sample,
    range: NoteRange,
    rate: f64,
    curve: &Curve,
) -> Recording<C::Envelope> {
    let rate = own_rate::<C>(sample, range, rate);
    let Fitted {
        samples,
        repeat,
        rate,
    } = fit(sample, rate, C::BLOCK, |samples, place, ratio| {
        curve.at(samples, place, ratio)
    });
    let mut samples: Vec<f32> = samples.into_iter().map(|s| s as f32).collect();
    let repeat = repeat.unwrap_or_else(|| {
        let end = silence::<C>(samples.len());
        samples.resize(end + C::BLOCK, 0.0);
        end
    });
    let place = f64::from(UNCHANGED) + 192.0 * (rate / C::RATE).log2();
    Recording {
        samples,
        repeat,
        offset: (place - f64::from(sample.root)).round() as i16,
        envelope: C::Envelope::HELD,
        release: C::release(20.0 / sample.fall()),
    }
}
