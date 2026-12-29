//! What a sound chip without FM plays: recordings of the instruments, made when the
//! program is built. Those that are recordings already are made to fit.
//!
//! An instrument is recorded once for every two octaves in which it is struck. A
//! recording has the beginning of the note and a part that repeats, both with the
//! loudness of the note taken out of them, which the envelope of the [`Chip`]
//! puts back in. All of them share its memory, so the more there are, the shorter they get.
#![forbid(unsafe_code)]

mod blocks;
mod envelope;
mod noise;
mod note;
mod rate;
mod recorded;

use rivet_mir::footprint::Remark;
use rivet_mir::instruments::{NoteRange, Sample, Timbre};

pub use blocks::{Block, Decoder, blocks, decoded};
pub use envelope::{Envelope, decibels};
pub use noise::{NOISES, noise, noise_pitch};
use note::Note;
pub use note::{Recording, UNCHANGED};
use rate::Curve;

/// What recordings are made for.
pub trait Chip {
    /// How loud a note is over time, by the settings of a voice.
    type Envelope: Envelope;
    /// The samples of the chip per second.
    const RATE: f64;
    /// How much faster than that it plays a recording at most.
    const FASTEST: f64;
    /// The samples of a block, and the bytes they take.
    const BLOCK: usize;
    /// See [`Chip::BLOCK`].
    const BYTES: usize;
    /// The bytes that a [`Zone`] takes beside its recording.
    const ZONE_BYTES: usize;
    /// The most recordings of a program.
    const MOST_RECORDINGS: usize;
    /// How long recordings can be, from the best to the shortest.
    const LENGTHS: &'static [Length];
    /// Every sixteenth weight with which the chip draws a curve through the samples, from
    /// two samples away to where a sample is.
    const WEIGHTS: [f64; 33];

    /// The setting that has a note fall by 20 decibels in `seconds` once it is let go.
    fn release(seconds: f64) -> u8;
}

/// How long the parts of a recording are, in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Length {
    start: f64,
    repeat: f64,
    /// Samples per second of an instrument that is a recording.
    rate: f64,
}

/// What an instrument is recorded from, for some of its notes.
enum Sounding<'a> {
    Noise,
    Note(Note),
    Sample(&'a Sample),
}

impl Sounding<'_> {
    /// The bytes its recording takes at a length, without making it.
    fn size<C: Chip>(&self, range: NoteRange, length: Length) -> usize {
        let samples = match self {
            Sounding::Noise => 0,
            Sounding::Note(note) => note.length::<C>(length),
            Sounding::Sample(sample) => recorded::length::<C>(sample, range, length.rate),
        };
        samples / C::BLOCK * C::BYTES
    }

    fn record<C: Chip>(
        &self,
        range: NoteRange,
        length: Length,
        curve: &Curve,
    ) -> Option<Recording<C::Envelope>> {
        match self {
            Sounding::Noise => None,
            Sounding::Note(note) => Some(note.record::<C>(length, curve)),
            Sounding::Sample(sample) => {
                Some(recorded::record::<C>(sample, range, length.rate, curve))
            }
        }
    }
}

impl Length {
    /// The seconds before what repeats and of that, and the samples per second of an
    /// instrument that is a recording.
    pub const fn new(start: f64, repeat: f64, rate: f64) -> Length {
        Length {
            start,
            repeat,
            rate,
        }
    }
}

/// Which of [`Chip::LENGTHS`] the recordings have.
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    /// Counted from 1, which is the best.
    step: usize,
    /// How many there are.
    steps: usize,
    length: Length,
}

impl Quality {
    /// It for people.
    pub fn remarks(self) -> Vec<Remark> {
        let Length { start, rate, .. } = self.length;
        let step = format!("{} of {}", self.step, self.steps);
        let values = [
            ("Recordings: step (1 is best)", step),
            ("Recordings: attack", format!("{start:.2} s")),
            ("Recordings: rate", format!("{} kHz", rate / 1000.0)),
        ];
        values
            .map(|(name, value)| Remark {
                name: name.into(),
                value,
            })
            .into()
    }
}

/// How an instrument plays the notes up to one.
pub struct Zone<E> {
    /// The highest pitch that is played like this.
    pub highest: u16,
    /// What is played, or nothing for noise.
    pub recording: Option<Recording<E>>,
}

/// The zones of each instrument, from the lowest.
pub type Zones<E> = Vec<Vec<Zone<E>>>;

/// What to record of an instrument, if it is struck.
fn notes(instrument: &Timbre, range: Option<NoteRange>) -> Vec<(NoteRange, Sounding<'_>)> {
    let Some(range) = range else {
        return Vec::new();
    };
    match instrument {
        Timbre::Noise => vec![(range, Sounding::Noise)],
        Timbre::Sample(sample) => vec![(range, Sounding::Sample(sample))],
        Timbre::Patch(patch) => {
            let parts = range.parts().into_iter();
            // Notes below the recorded one get duller, those above only shorter.
            let pitch = |part: NoteRange| part.low + (part.high - part.low) / 5 * 2;
            parts
                .map(|part| (part, Sounding::Note(Note::listen(patch, pitch(part)))))
                .collect()
        }
    }
}

/// Records the instruments at the notes they are struck at, as long as they can be
/// to take no more than `room` bytes together. Also says how good they are, if anything
/// had to be recorded.
///
/// # Errors
///
/// When there are too many of them, or the shortest do not fit. The message says so.
pub fn zones<C: Chip>(
    instruments: &[Timbre],
    ranges: &[Option<NoteRange>],
    room: usize,
) -> Result<(Zones<C::Envelope>, Option<Quality>), String> {
    if instruments.len() != ranges.len() || !instruments.iter().all(Timbre::is_valid) {
        return Err("the instruments are malformed".into());
    }
    let pairs = instruments.iter().zip(ranges);
    let notes: Vec<_> = pairs.map(|(i, range)| notes(i, *range)).collect();
    let count = notes.iter().flatten();
    let count = count.filter(|n| !matches!(n.1, Sounding::Noise)).count();
    if count > C::MOST_RECORDINGS {
        let most = C::MOST_RECORDINGS;
        return Err(format!("there are more than {most} recordings"));
    }
    let size = |length: Length| -> usize {
        let parts = notes.iter().flatten();
        let size = |(range, sounding): &(NoteRange, Sounding)| sounding.size::<C>(*range, length);
        parts.map(|part| C::ZONE_BYTES + size(part)).sum()
    };
    // Recording takes far longer than counting, so only the length that is taken is.
    let mut steps = (1..).zip(C::LENGTHS);
    let found = steps.find(|(_, length)| size(**length) <= room);
    let (step, length) =
        found.ok_or("the instruments do not fit in the sound memory beside the songs")?;
    let curve = Curve::new(&C::WEIGHTS);
    let zone = |(range, sounding): &(NoteRange, Sounding)| Zone {
        highest: range.high,
        recording: sounding.record::<C>(*range, *length, &curve),
    };
    let zones = notes.iter().map(|parts| parts.iter().map(zone).collect());
    let quality = Quality {
        step,
        steps: C::LENGTHS.len(),
        length: *length,
    };
    Ok((zones.collect(), (count > 0).then_some(quality)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::instruments::{FmPatch, Operator};

    /// A chip that has nothing to say about loudness.
    struct Plain;

    #[derive(Clone, Copy)]
    struct Held;

    impl Envelope for Held {
        const HELD: Held = Held;

        fn level(self, _seconds: f64) -> f64 {
            1.0
        }

        fn all() -> impl Iterator<Item = Held> {
            [Held].into_iter()
        }
    }

    impl Chip for Plain {
        type Envelope = Held;
        const RATE: f64 = 32_000.0;
        const FASTEST: f64 = 4.0;
        const BLOCK: usize = 16;
        const BYTES: usize = 9;
        const ZONE_BYTES: usize = 0;
        const MOST_RECORDINGS: usize = 64;
        const LENGTHS: &'static [Length] = &[
            Length::new(0.30, 0.10, 22_050.0),
            Length::new(0.24, 0.08, 18_000.0),
            Length::new(0.18, 0.07, 15_000.0),
            Length::new(0.13, 0.06, 12_500.0),
            Length::new(0.09, 0.05, 10_500.0),
            Length::new(0.06, 0.03, 9_000.0),
            Length::new(0.03, 0.02, 7_500.0),
            Length::new(0.03, 0.02, 6_000.0),
            Length::new(0.03, 0.02, 5_000.0),
            Length::new(0.03, 0.02, 4_000.0),
        ];
        const WEIGHTS: [f64; 33] = [1.0; 33];

        fn release(_seconds: f64) -> u8 {
            0
        }
    }

    /// Numbers without a pattern, below `limit`.
    fn numbers(mut seed: u32) -> impl FnMut(u8) -> u8 {
        move |limit| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as u8 % limit
        }
    }

    fn patch(seed: u32) -> Timbre {
        let mut below = numbers(seed);
        let mut operator = || Operator {
            attack: below(32),
            decay: below(32),
            sustain: below(16),
            fade: below(32),
            release: below(16),
            level: below(128),
            multiple: below(16),
            detune: below(7) as i8 - 3,
            scaling: below(4),
        };
        let operators = std::array::from_fn(|_| operator());
        Timbre::Patch(FmPatch {
            algorithm: below(8),
            feedback: below(8),
            operators,
        })
    }

    #[test]
    fn the_size_is_known_before_anything_is_recorded() {
        // Some notes are over before a recording is, and others go on.
        let patches = (0..8).map(|seed| (patch(seed), u16::from(numbers(seed)(120)) * 16));
        let loops = [None, Some(0), Some(31_990), Some(20_001)];
        let samples = loops.map(|repeat| [36, 84].map(|note| (tone(1, repeat), note * 16)));
        let all: Vec<_> = patches.chain(samples.into_iter().flatten()).collect();
        let curve = Curve::new(&Plain::WEIGHTS);
        let mut over = 0;
        for (instrument, note) in &all {
            let range = NoteRange::of(*note).with(note + 200);
            for (part, sounding) in notes(instrument, Some(range)) {
                for &length in Plain::LENGTHS {
                    let recording = sounding
                        .record::<Plain>(part, length, &curve)
                        .expect("no noise");
                    let bytes = recording.samples.len() / 16 * 9;
                    assert_eq!(bytes, sounding.size::<Plain>(part, length));
                    over += u32::from(recording.samples.ends_with(&[0.0; 16]));
                }
            }
        }
        assert!(
            (40..120).contains(&over),
            "{over} recordings end with silence"
        );
    }

    fn tone(seconds: u32, repeat: Option<u32>) -> Timbre {
        let wave = |i: u32| ((f64::from(i) * 0.1).sin() * 20_000.0) as i16;
        Timbre::Sample(Sample {
            samples: (0..seconds * 32_000).map(wave).collect(),
            rate: 32_000,
            root: 60 * 16,
            repeat,
            release: 8,
        })
    }
}
