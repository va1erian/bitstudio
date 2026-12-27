//! What the sound processor plays instead of FM: recordings of the instruments,
//! made when the program is built. Those that are recordings already are made to fit.
//!
//! An instrument is recorded once for every two octaves in which it is struck. A
//! recording has the beginning of the note and a part that repeats, both with the
//! loudness of the note taken out of them, which the sound processor's envelope
//! puts back in. All of them share 64 KiB with the driver and the songs, so the more there are,
//! the shorter they get.

mod brr;
mod envelope;
mod note;
mod rate;
mod recorded;

use rivet_mir::footprint::Remark;
use rivet_mir::instruments::{MAX_RECORDINGS, NoteRange, Sample, Timbre};

use crate::spc::ZONE_BYTES;

pub(crate) use envelope::Envelope;
use note::Note;
pub(crate) use note::{Recording, UNCHANGED};

/// How long the parts of a recording are, in seconds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Length {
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
    fn size(&self, range: NoteRange, length: Length) -> usize {
        let samples = match self {
            Sounding::Noise => 0,
            Sounding::Note(note) => note.length(length),
            Sounding::Sample(sample) => recorded::length(sample, range, length.rate),
        };
        samples / brr::BLOCK * brr::BYTES
    }

    fn record(&self, range: NoteRange, length: Length) -> Option<Recording> {
        match self {
            Sounding::Noise => None,
            Sounding::Note(note) => Some(note.record(length)),
            Sounding::Sample(sample) => Some(recorded::record(sample, range, length.rate)),
        }
    }
}

/// From the best to the shortest. Longer ones would hardly sound better, and take
/// longer to send when the console is turned on.
const LENGTHS: [Length; 10] = [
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

impl Length {
    const fn new(start: f64, repeat: f64, rate: f64) -> Length {
        Length {
            start,
            repeat,
            rate,
        }
    }
}

/// Which of [`LENGTHS`] the recordings have.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Quality {
    /// Counted from 1, which is the best.
    step: usize,
    length: Length,
}

impl Quality {
    /// It for people.
    pub(crate) fn remarks(self) -> Vec<Remark> {
        let Length { start, rate, .. } = self.length;
        let step = format!("{} of {}", self.step, LENGTHS.len());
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
pub(crate) struct Zone {
    /// The highest pitch that is played like this.
    pub(crate) highest: u16,
    /// What is played, or nothing for noise.
    pub(crate) recording: Option<Recording>,
}

/// The zones of each instrument, from the lowest.
pub(crate) type Zones = Vec<Vec<Zone>>;

impl Recording {
    /// It in the format of the sound processor, and at which byte it repeats.
    pub(crate) fn encoded(&self) -> (Vec<u8>, usize) {
        let bytes = brr::encode(&self.samples, self.repeat);
        (bytes, self.repeat / brr::BLOCK * brr::BYTES)
    }
}

/// A silent recording, for noise to play over.
pub(crate) fn silence() -> Vec<u8> {
    brr::encode(&[0.0; brr::BLOCK], 0)
}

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
/// to take no more than `room` bytes together, with what the driver needs to know of
/// their zones. Also says how good they are, if anything had to be recorded.
pub(crate) fn zones(
    instruments: &[Timbre],
    ranges: &[Option<NoteRange>],
    room: usize,
) -> Result<(Zones, Option<Quality>), String> {
    if instruments.len() != ranges.len() || !instruments.iter().all(Timbre::is_valid) {
        return Err("the instruments are malformed".into());
    }
    let pairs = instruments.iter().zip(ranges);
    let notes: Vec<_> = pairs.map(|(i, range)| notes(i, *range)).collect();
    let count = notes.iter().flatten();
    let count = count.filter(|n| !matches!(n.1, Sounding::Noise)).count();
    if count > MAX_RECORDINGS {
        return Err(format!("there are more than {MAX_RECORDINGS} recordings"));
    }
    let size = |length: Length| -> usize {
        let parts = notes.iter().flatten();
        let size = |(range, sounding): &(NoteRange, Sounding)| sounding.size(*range, length);
        parts.map(|part| ZONE_BYTES + size(part)).sum()
    };
    // Recording takes far longer than counting, so only the length that is taken is.
    let mut steps = (1..).zip(LENGTHS);
    let found = steps.find(|(_, length)| size(*length) <= room);
    let (step, length) =
        found.ok_or("the instruments do not fit in the sound memory beside the songs")?;
    let zone = |(range, sounding): &(NoteRange, Sounding)| Zone {
        highest: range.high,
        recording: sounding.record(*range, length),
    };
    let zones = notes.iter().map(|parts| parts.iter().map(zone).collect());
    let quality = (count > 0).then_some(Quality { step, length });
    Ok((zones.collect(), quality))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::instruments::{FmPatch, Operator};

    /// What a program with a few songs leaves for recordings.
    const FREE: usize = 0xE800;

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

    /// As many as there can be, whatever they sound like and at any pitch.
    #[test]
    fn all_the_recordings_that_are_allowed_fit() {
        let count = MAX_RECORDINGS as u32;
        let instruments: Vec<_> = (0..count).map(patch).collect();
        let pitch = |at: u32| Some(NoteRange::of((at * 2047 / (count - 1)) as u16));
        let ranges: Vec<_> = (0..count).map(pitch).collect();
        let (zones, _) = zones(&instruments, &ranges, FREE).expect("they fit");
        for recording in zones.iter().flatten().filter_map(|z| z.recording.as_ref()) {
            let (bytes, repeat) = recording.encoded();
            assert!(repeat < bytes.len() && repeat % brr::BYTES == 0);
            assert!(recording.samples.iter().all(|sample| sample.is_finite()));
        }
    }

    #[test]
    fn the_size_is_known_before_anything_is_recorded() {
        // Some notes are over before a recording is, and others go on.
        let patches = (0..8).map(|seed| (patch(seed), u16::from(numbers(seed)(120)) * 16));
        let loops = [None, Some(0), Some(31_990), Some(20_001)];
        let samples = loops.map(|repeat| [36, 84].map(|note| (tone(1, repeat), note * 16)));
        let all: Vec<_> = patches.chain(samples.into_iter().flatten()).collect();
        let mut over = 0;
        for (instrument, note) in &all {
            let range = NoteRange::of(*note).with(note + 200);
            for (part, sounding) in notes(instrument, Some(range)) {
                for length in LENGTHS {
                    let recording = sounding.record(part, length).expect("no noise");
                    assert_eq!(recording.encoded().0.len(), sounding.size(part, length));
                    over += u32::from(recording.samples.ends_with(&[0.0; brr::BLOCK]));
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

    #[test]
    fn samples_are_as_good_as_there_is_room_for() {
        let bytes = |count: usize, repeat| {
            let ranges = vec![Some(NoteRange::of(60 * 16)); count];
            let (zones, _) = zones(&vec![tone(1, repeat); count], &ranges, FREE)?;
            let recording = zones[0][0].recording.as_ref().expect("a sample");
            let (bytes, repeat) = recording.encoded();
            assert!(repeat < bytes.len() && repeat % brr::BYTES == 0);
            Ok::<_, String>(bytes.len())
        };
        for repeat in [None, Some(0), Some(31_999)] {
            let few = bytes(1, repeat).expect("it fits");
            let many = bytes(8, repeat).expect("they fit");
            assert!(few > 12_000 && many < few * 2 / 3, "{few} and {many}");
            assert!(
                bytes(40, repeat)
                    .expect_err("no room")
                    .contains("do not fit")
            );
        }
    }

    #[test]
    fn a_sample_is_played_at_its_own_pitch() {
        for (low, high) in [(60, 60), (30, 60), (24, 119)] {
            let range = NoteRange::of(low * 16).with(high * 16);
            let (zones, _) = zones(&[tone(1, Some(0))], &[Some(range)], FREE).expect("it fits");
            let recording = zones[0][0].recording.as_ref().expect("a sample");
            // At its root, it takes a second to play all of it.
            let octaves = f64::from(60 * 16 + recording.offset - UNCHANGED as i16) / 192.0;
            let seconds = recording.samples.len() as f64 / 32_000.0 / octaves.exp2();
            assert!((seconds - 1.0).abs() < 0.005, "{seconds}");
            let highest = high as i16 * 16 + recording.offset;
            assert!(highest <= UNCHANGED as i16 + 2 * 192, "{highest}");
        }
    }

    #[test]
    fn fewer_recordings_are_longer() {
        let length = |count: usize| {
            let steady = Operator {
                attack: 31,
                release: 8,
                multiple: 1,
                decay: 0,
                sustain: 0,
                fade: 0,
                level: 0,
                detune: 0,
                scaling: 0,
            };
            let organ = Timbre::Patch(FmPatch {
                algorithm: 7,
                feedback: 0,
                operators: [steady; 4],
            });
            let instruments = vec![organ; count];
            let ranges = vec![Some(NoteRange::of(60 * 16)); count];
            let (zones, _) = zones(&instruments, &ranges, FREE).expect("they fit");
            zones[0][0].recording.as_ref().map(|r| r.samples.len())
        };
        let lengths = [4, 20, 60].map(length);
        assert!(lengths.is_sorted_by(|a, b| a > b), "{lengths:?}");
    }
}
