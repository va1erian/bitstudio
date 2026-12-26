//! What the sound processor plays instead of FM: recordings of the instruments,
//! made when the program is built.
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

use rivet_mir::instruments::{FmInstrument, MAX_RECORDINGS, NoteRange};

use crate::spc::ZONE_BYTES;

pub(crate) use envelope::Envelope;
use note::Note;
pub(crate) use note::{Recording, UNCHANGED};

/// How long the parts of a recording are, in seconds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Length {
    start: f64,
    repeat: f64,
}

/// From the best to the shortest. Longer ones would hardly sound better, and take
/// longer to send when the console is turned on.
const LENGTHS: [Length; 7] = [
    Length::new(0.30, 0.10),
    Length::new(0.24, 0.08),
    Length::new(0.18, 0.07),
    Length::new(0.13, 0.06),
    Length::new(0.09, 0.05),
    Length::new(0.06, 0.03),
    Length::new(0.03, 0.02),
];

impl Length {
    const fn new(start: f64, repeat: f64) -> Length {
        Length { start, repeat }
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

    /// The bytes it takes.
    fn size(&self) -> usize {
        self.samples.len() / brr::BLOCK * brr::BYTES
    }
}

/// A silent recording, for noise to play over.
pub(crate) fn silence() -> Vec<u8> {
    brr::encode(&[0.0; brr::BLOCK], 0)
}

/// The notes to record of each instrument that is struck; none of noise.
fn notes(instrument: &FmInstrument, range: Option<NoteRange>) -> Vec<(NoteRange, Option<Note>)> {
    let Some(range) = range else {
        return Vec::new();
    };
    match instrument {
        FmInstrument::Noise => vec![(range, None)],
        FmInstrument::Patch(patch) => {
            let parts = range.parts().into_iter();
            // Notes below the recorded one get duller, those above only shorter.
            let pitch = |part: NoteRange| part.low + (part.high - part.low) / 5 * 2;
            parts
                .map(|part| (part, Some(Note::listen(patch, pitch(part)))))
                .collect()
        }
    }
}

/// Records the instruments at the notes they are struck at, as long as they can be
/// to take no more than `room` bytes together, with what the driver needs to know of
/// their zones.
pub(crate) fn zones(
    instruments: &[FmInstrument],
    ranges: &[Option<NoteRange>],
    room: usize,
) -> Result<Zones, String> {
    if instruments.len() != ranges.len() || !instruments.iter().all(FmInstrument::is_valid) {
        return Err("the instruments are malformed".into());
    }
    let pairs = instruments.iter().zip(ranges);
    let notes: Vec<_> = pairs.map(|(i, range)| notes(i, *range)).collect();
    let count = notes.iter().flatten().filter(|n| n.1.is_some()).count();
    if count > MAX_RECORDINGS {
        return Err(format!("there are more than {MAX_RECORDINGS} recordings"));
    }
    let recorded = |length: Length| -> Zones {
        let zone = |(range, note): &(NoteRange, Option<Note>)| Zone {
            highest: range.high,
            recording: note.as_ref().map(|note| note.record(length)),
        };
        let zones = notes.iter().map(|parts| parts.iter().map(zone).collect());
        zones.collect()
    };
    let size = |zones: &Zones| -> usize {
        let size = |zone: &Zone| ZONE_BYTES + zone.recording.as_ref().map_or(0, Recording::size);
        zones.iter().flatten().map(size).sum()
    };
    let mut tried = LENGTHS.into_iter().map(recorded);
    tried
        .find(|zones| size(zones) <= room)
        .ok_or_else(|| "the instruments do not fit in the sound memory beside the songs".into())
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

    fn patch(seed: u32) -> FmInstrument {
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
        FmInstrument::Patch(FmPatch {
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
        let zones = zones(&instruments, &ranges, FREE).expect("they fit");
        for recording in zones.iter().flatten().filter_map(|z| z.recording.as_ref()) {
            let (bytes, repeat) = recording.encoded();
            assert!(repeat < bytes.len() && repeat % brr::BYTES == 0);
            assert!(recording.samples.iter().all(|sample| sample.is_finite()));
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
            let organ = FmInstrument::Patch(FmPatch {
                algorithm: 7,
                feedback: 0,
                operators: [steady; 4],
            });
            let instruments = vec![organ; count];
            let ranges = vec![Some(NoteRange::of(60 * 16)); count];
            let zones = zones(&instruments, &ranges, FREE).expect("they fit");
            zones[0][0].recording.as_ref().map(|r| r.samples.len())
        };
        let lengths = [4, 20, 60].map(length);
        assert!(lengths.is_sorted_by(|a, b| a > b), "{lengths:?}");
    }
}
