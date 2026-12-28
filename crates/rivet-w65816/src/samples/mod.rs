//! What the sound processor plays instead of FM: recordings of the instruments. They
//! share 64 KiB with the driver and the songs.

mod brr;
mod envelope;

use rivet_mir::instruments::MAX_RECORDINGS;
use rivet_record::{Chip, Length};

use crate::spc::ZONE_BYTES;

use envelope::DSP_RATE;
pub(crate) use envelope::Envelope;

/// The sound processor.
pub(crate) struct Dsp;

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

/// Every sixteenth weight of the interpolation, of 2048, from two samples away to
/// where a sample is (jgenesis snes-core/src/apu/dsp/tables.rs, `GAUSSIAN`; also
/// fullsnes, "SNES APU DSP BRR Pitch").
const WEIGHTS: [f64; 33] = [
    0.0, 1.0, 2.0, 6.0, 11.0, 18.0, 28.0, 41.0, 58.0, 78.0, 104.0, 134.0, 171.0, 212.0, 260.0,
    314.0, 374.0, 439.0, 508.0, 582.0, 659.0, 737.0, 816.0, 894.0, 969.0, 1040.0, 1106.0, 1164.0,
    1213.0, 1253.0, 1282.0, 1299.0, 1305.0,
];

impl Chip for Dsp {
    type Envelope = Envelope;
    const RATE: f64 = DSP_RATE;
    /// fullsnes, "SNES APU DSP BRR Pitch".
    const FASTEST: f64 = 4.0;
    const BLOCK: usize = brr::BLOCK;
    const BYTES: usize = brr::BYTES;
    const ZONE_BYTES: usize = ZONE_BYTES;
    const MOST_RECORDINGS: usize = MAX_RECORDINGS;
    const LENGTHS: &'static [Length] = &LENGTHS;
    const WEIGHTS: [f64; 33] = WEIGHTS;

    /// The `GAIN` register.
    fn release(seconds: f64) -> u8 {
        envelope::release(seconds)
    }
}

pub(crate) type Recording = rivet_record::Recording<Envelope>;
pub(crate) type Zone = rivet_record::Zone<Envelope>;
pub(crate) type Zones = rivet_record::Zones<Envelope>;

/// A recording in the format of the sound processor, and at which byte it repeats.
pub(crate) fn encoded(recording: &Recording) -> (Vec<u8>, usize) {
    let bytes = brr::encode(&recording.samples, recording.repeat);
    (bytes, recording.repeat / brr::BLOCK * brr::BYTES)
}

/// A silent recording, for noise to play over.
pub(crate) fn silence() -> Vec<u8> {
    brr::encode(&[0.0; brr::BLOCK], 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::instruments::{FmPatch, NoteRange, Operator, Sample, Timbre};
    use rivet_record::{UNCHANGED, zones};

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
        let (zones, _) = zones::<Dsp>(&instruments, &ranges, FREE).expect("they fit");
        for recording in zones.iter().flatten().filter_map(|z| z.recording.as_ref()) {
            let (bytes, repeat) = encoded(recording);
            assert!(repeat < bytes.len() && repeat % brr::BYTES == 0);
            assert!(recording.samples.iter().all(|sample| sample.is_finite()));
        }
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
            let (zones, _) = zones::<Dsp>(&vec![tone(1, repeat); count], &ranges, FREE)?;
            let recording = zones[0][0].recording.as_ref().expect("a sample");
            let (bytes, repeat) = encoded(recording);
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
            let (zones, _) =
                zones::<Dsp>(&[tone(1, Some(0))], &[Some(range)], FREE).expect("it fits");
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
            let (zones, _) = zones::<Dsp>(&instruments, &ranges, FREE).expect("they fit");
            zones[0][0].recording.as_ref().map(|r| r.samples.len())
        };
        let lengths = [4, 20, 60].map(length);
        assert!(lengths.is_sorted_by(|a, b| a > b), "{lengths:?}");
    }
}
