//! One note of an FM voice, as a chip is to have it.

use rivet_fm::{LOUDEST, LowPass, RATE, Voice, hertz};
use rivet_mir::instruments::FmPatch;

use crate::envelope::{Envelope, ROOM, nearest};
use crate::rate::Curve;
use crate::{Chip, Length};

/// How long a note is listened to, to find its envelope.
const HEARD: f64 = 1.6;
/// The time between two measures of its loudness.
const HOP: f64 = 0.005;
/// The samples of a recording per second, about. The console's filter leaves
/// little above half of that.
const RECORDED: f64 = 16_000.0;
/// What is this much quieter than the loudest is as good as silent.
const SILENT: f64 = 0.004;

/// The pitch, with the [`Recording::offset`] added to it, at which a sample is played as it was recorded.
pub const UNCHANGED: u16 = 1024;

/// A note as the Mega Drive plays it, held.
pub(super) struct Note {
    pitch: u16,
    /// The periods of the note after which its sound repeats.
    unit: usize,
    samples: Vec<f64>,
    loudness: Vec<(f64, f64)>,
    /// The seconds in which it falls by 20 decibels once let go.
    release: f64,
}

/// What the chip plays.
#[derive(Clone, Debug)]
pub struct Recording<E> {
    /// Whole blocks, as parts of what a channel of the chip gives at most.
    pub samples: Vec<f32>,
    /// Where it repeats from.
    pub repeat: usize,
    /// What to add to a pitch, in sixteenths of a semitone, for the pitch that
    /// [`UNCHANGED`] belongs to.
    pub offset: i16,
    /// How loud it is over time.
    pub envelope: E,
    /// What [`Chip::release`] says for a note let go.
    pub release: u8,
}

/// How a repeating part fits into whole blocks.
struct Loop {
    seconds: f64,
    /// Its samples.
    length: usize,
    offset: i16,
}

/// How a note is cut to a length, known before anything is recorded.
struct Cut {
    /// The samples before what repeats.
    start: usize,
    repeat: Loop,
    /// Whether the note is over by then, so that a block of silence repeats.
    over: bool,
}

impl Loop {
    /// Samples per second.
    fn rate(&self) -> f64 {
        self.length as f64 / self.seconds
    }
}

impl Cut {
    /// All its samples, in blocks of `block`.
    fn length(&self, block: usize) -> usize {
        self.start + if self.over { block } else { self.repeat.length }
    }
}

impl Note {
    pub(super) fn listen(patch: &FmPatch, pitch: u16) -> Note {
        let mut voice = Voice::new(patch);
        voice.tune(pitch);
        voice.strike();
        let mut filter = LowPass::default();
        let samples: Vec<f64> = (0..(HEARD * RATE) as usize)
            .map(|_| filter.next(voice.sample().into()) / f64::from(LOUDEST))
            .collect();
        let halves = patch
            .operators
            .iter()
            .any(|operator| operator.multiple == 0);
        let unit = 1 + usize::from(halves);
        let window = (2.0 * unit as f64 / hertz(pitch)).max(0.02);
        Note {
            pitch,
            unit,
            loudness: loudness(&samples, window),
            samples,
            release: falling(voice),
        }
    }

    /// How loud it is after some seconds.
    pub(super) fn level(&self, seconds: f64) -> f64 {
        let place = seconds / HOP;
        let last = self.loudness.len() - 1;
        let at = (place as usize).min(last);
        let (from, to) = (self.loudness[at].1, self.loudness[(at + 1).min(last)].1);
        (from + (to - from) * place.fract()).max(1e-6)
    }

    fn loudest(&self) -> f64 {
        let levels = self.loudness.iter().map(|l| l.1);
        levels.fold(1e-6, f64::max)
    }

    /// When it has become silent, if it does.
    fn end(&self) -> Option<f64> {
        let heard = self.loudest() * SILENT;
        let last = self.loudness.iter().rposition(|l| l.1 > heard);
        let after = self.loudness.get(last? + 1)?;
        Some(after.0)
    }

    fn cut<C: Chip>(&self, length: Length) -> Cut {
        let ends = self.end().filter(|end| *end < length.start + length.repeat);
        let repeat = self.repeat::<C>(length.repeat);
        let blocks = ends.unwrap_or(length.start) * repeat.rate() / C::BLOCK as f64;
        Cut {
            start: (blocks.ceil() as usize).max(1) * C::BLOCK,
            repeat,
            over: ends.is_some(),
        }
    }

    /// The samples that [`Note::record`] makes at this length.
    pub(super) fn length<C: Chip>(&self, length: Length) -> usize {
        self.cut::<C>(length).length(C::BLOCK)
    }

    /// Records it with a beginning and a repeating part of about `length`.
    pub(super) fn record<C: Chip>(&self, length: Length, curve: &Curve) -> Recording<C::Envelope> {
        let cut = self.cut::<C>(length);
        let (start, rate) = (cut.start, cut.repeat.rate());
        let free = start as f64 / rate;
        let envelope: C::Envelope = nearest(&self.loudness, free);
        let samples = if cut.over {
            let mut samples = self.flat(start, rate, free, envelope, curve);
            samples.resize(cut.length(C::BLOCK), 0.0);
            samples
        } else {
            let mut samples = self.flat(cut.length(C::BLOCK), rate, free, envelope, curve);
            blend(&mut samples, start);
            samples
        };
        Recording {
            samples,
            repeat: start,
            offset: cut.repeat.offset,
            envelope,
            release: C::release(self.release),
        }
    }

    /// Whole periods that last about `seconds`, in whole blocks at such a rate
    /// that the note is in tune: pitches are counted in sixteenths of a semitone.
    fn repeat<C: Chip>(&self, seconds: f64) -> Loop {
        let period = self.unit as f64 / hertz(self.pitch);
        let most = (2.0 * seconds / period).ceil() as usize;
        let candidates = (1..=most).flat_map(|periods| {
            let blocks = periods as f64 * period * RECORDED / C::BLOCK as f64;
            let near = (blocks * 0.85) as usize..=(blocks * 1.2) as usize + 1;
            near.map(move |blocks| (periods as f64 * period, blocks.max(1) * C::BLOCK))
        });
        let judged = candidates.map(|(lasts, length)| {
            let rate = length as f64 / lasts;
            let place = f64::from(UNCHANGED) + 192.0 * (rate / C::RATE).log2();
            let offset = place - f64::from(self.pitch);
            let false_by = (offset - offset.round()).abs();
            let cost =
                10.0 * false_by + (lasts / seconds).ln().abs() + 2.0 * (rate / RECORDED).ln().abs();
            let found = Loop {
                seconds: lasts,
                length,
                offset: offset.round() as i16,
            };
            (cost, found)
        });
        let best = judged.min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, found) = best.expect("there is always one of one period");
        found
    }

    /// Samples at another rate, as loud as the envelope needs them to be: up to
    /// `free` seconds, both together are the note, and from there on the samples
    /// are always as loud.
    fn flat(
        &self,
        count: usize,
        rate: f64,
        free: f64,
        envelope: impl Envelope,
        curve: &Curve,
    ) -> Vec<f32> {
        // An envelope that falls too early cannot be made up for without end.
        let most = 10f64.powf(ROOM / 20.0) * self.loudest();
        let needed = |seconds| envelope.level(seconds).max(self.level(seconds) / most);
        let last = needed(free) / self.level(free);
        let sample = |place: usize| {
            let seconds = place as f64 / rate;
            let wanted = if seconds < free {
                needed(seconds)
            } else {
                last * self.level(seconds)
            };
            (curve.at(&self.samples, seconds * RATE, RATE / rate) / wanted) as f32
        };
        (0..count).map(sample).collect()
    }
}

/// The loudness every [`HOP`], each measured over `window` seconds.
fn loudness(samples: &[f64], window: f64) -> Vec<(f64, f64)> {
    let reach = (window * RATE / 2.0) as usize;
    let measure = |time: f64| {
        let middle = (time * RATE) as usize;
        let part = &samples[middle.saturating_sub(reach)..(middle + reach).min(samples.len())];
        let power = part.iter().map(|s| s * s).sum::<f64>() / part.len().max(1) as f64;
        (time, power.sqrt())
    };
    let count = (samples.len() as f64 / RATE / HOP) as usize;
    (0..count).map(|at| measure(at as f64 * HOP)).collect()
}

/// Has the end of the samples pass into what comes before `repeat`, so that they
/// go on there without a step.
fn blend(samples: &mut [f32], repeat: usize) {
    let length = samples.len() - repeat;
    let passed = length.min(repeat);
    for at in 0..passed {
        let weight = (at + 1) as f32 / passed as f32;
        let before = samples[repeat - passed + at];
        let end = &mut samples[repeat + length - passed + at];
        *end += (before - *end) * weight;
    }
}

/// The seconds in which a voice falls by 20 decibels once let go.
fn falling(mut voice: Voice) -> f64 {
    const PART: f64 = 0.02;
    voice.release();
    let mut part = || -> f64 {
        let samples = (0..(PART * RATE) as usize).map(|_| f64::from(voice.sample()).powi(2));
        samples.sum()
    };
    let loud = part();
    // Those that never fall so far were over before.
    let parts = (1..100).find(|_| part() < loud / 100.0).unwrap_or(1);
    PART * f64::from(parts)
}
