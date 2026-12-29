//! What `runtime/sound.s` mixes: recordings of the instruments, 16 bits a sample. The console
//! has no chip that plays notes, only one that plays what is in the memory.

mod envelope;

use rivet_mips::{Item, Part, Value};
use rivet_mir::assets::Assets;
use rivet_mir::instruments::Timbre;
use rivet_record::{
    Chip, Length, NOISES, Quality, Recording, UNCHANGED, Zone, noise, noise_pitch, zones,
};

use envelope::Envelope;

/// The samples per second that are mixed, about: see [`CLOCKS`].
const RATE: f64 = 32_000.0;
/// The clocks of a sample: 48,681,818 of them make a second on a console for NTSC (libdragon,
/// `src/audio.c`, `AI_NTSC_DACRATE`).
pub const CLOCKS: u32 = 1521;
/// The samples that are mixed at once, over which a voice goes from one level to the next.
pub const CHUNK: usize = 32;
/// How much faster than it was made a recording is played at most.
const FASTEST: usize = 4;
/// The samples after the end of a recording, which are those that it goes on with. A chunk is
/// mixed without looking for the end, and there is one more for the way between two.
const BEYOND: usize = CHUNK * FASTEST + 4;
/// The bytes of an entry of `zones`.
pub const ENTRY: usize = 36;
/// What stands for the most a channel of the FM chip gives. Notes that swell need a bit more.
const FULL: f32 = 20_000.0;

/// The runtime as the recorder sees it.
struct Mixer;

/// From the best to the shortest.
const LENGTHS: [Length; 11] = [
    Length::new(0.45, 0.15, 32_000.0),
    Length::new(0.36, 0.12, 26_000.0),
    Length::new(0.30, 0.10, 22_050.0),
    Length::new(0.24, 0.08, 18_000.0),
    Length::new(0.18, 0.07, 15_000.0),
    Length::new(0.13, 0.06, 12_500.0),
    Length::new(0.09, 0.05, 10_500.0),
    Length::new(0.06, 0.03, 9_000.0),
    Length::new(0.03, 0.02, 7_500.0),
    Length::new(0.03, 0.02, 6_000.0),
    Length::new(0.03, 0.02, 4_000.0),
];

impl Chip for Mixer {
    type Envelope = Envelope;
    const RATE: f64 = RATE;
    const FASTEST: f64 = FASTEST as f64;
    const BLOCK: usize = 4;
    const BYTES: usize = 8;
    const ZONE_BYTES: usize = ENTRY + BEYOND * 2;
    /// As many as fit.
    const MOST_RECORDINGS: usize = usize::MAX;
    const LENGTHS: &'static [Length] = &LENGTHS;
    /// A straight line from each sample to the next.
    const WEIGHTS: [f64; 33] = {
        let mut weights = [0.0; 33];
        let mut at = 16;
        while at < 33 {
            weights[at] = (at - 16) as f64 / 16.0;
            at += 1;
        }
        weights
    };

    fn release(seconds: f64) -> u8 {
        envelope::release(seconds)
    }
}

/// The pitches of an octave, and the octave that the table of them is for. Those below have
/// halves of it.
const OCTAVE: u16 = 192;
const TOP: u16 = 7;
/// The bits behind the point of the numbers in that table.
const PITCH_BITS: i32 = 13;

/// The level of each volume, about 2 dB apart, of 2^32. At its loudest a voice has a sixth of
/// what comes out of the console, as on a PC.
fn loudness() -> [u32; 16] {
    let loudest = f64::from(i16::MAX) / 6.0 / f64::from(FULL) * 2f64.powi(32);
    std::array::from_fn(|level| match level {
        0 => 0,
        _ => (loudest * 10f64.powf(-((15 - level) as f64) / 10.0)).round() as u32,
    })
}

/// How fast a recording is played for each sixteenth of a semitone of the octave [`TOP`].
fn pitches() -> impl Iterator<Item = u16> {
    (TOP * OCTAVE..(TOP + 1) * OCTAVE).map(|pitch| {
        let octaves = (f64::from(pitch) - f64::from(UNCHANGED)) / f64::from(OCTAVE);
        (octaves.exp2() * f64::from(1 << PITCH_BITS)).round() as u16
    })
}

/// The samples of noise that repeat: half a second.
const NOISE_SAMPLES: usize = 16_384;

/// How the notes up to one are played, as `runtime/sound.s` reads it.
struct Entry {
    highest: u16,
    offset: i16,
    /// Steps of volume.
    quieter: u16,
    /// Where its recording begins in all of them, and how many samples it has and repeats.
    start: usize,
    samples: usize,
    repeats: usize,
    /// The words of [`Envelope::words`], and how much of its level goes once it is let go.
    envelope: [u32; 4],
}

impl Entry {
    fn items(&self) -> [Item; 5] {
        let number = |number: u32| Item::Word(Value::Number(number as i32));
        let halves = [self.highest, self.offset as u16, self.quieter, 0];
        [
            bytes(halves),
            Item::Word(Value::Symbol(
                "recordings".into(),
                (self.start * 2) as i32,
                Part::Whole,
            )),
            number(self.samples as u32),
            number(self.repeats as u32),
            bytes(
                self.envelope
                    .map(|word| [(word >> 16) as u16, word as u16])
                    .as_flattened()
                    .iter()
                    .copied(),
            ),
        ]
    }
}

fn bytes(halves: impl IntoIterator<Item = u16>) -> Item {
    Item::Bytes(halves.into_iter().flat_map(u16::to_be_bytes).collect())
}

/// The sounds of a program.
pub struct Sounds {
    recordings: Vec<i16>,
    /// How each instrument plays its notes.
    instruments: Vec<Vec<Entry>>,
    /// How good the recordings are, if there are any.
    pub quality: Option<Quality>,
}

impl Sounds {
    /// Those of a program without any.
    pub const fn none() -> Sounds {
        Sounds {
            recordings: Vec::new(),
            instruments: Vec::new(),
            quality: None,
        }
    }

    /// Records the instruments, in at most `room` bytes.
    ///
    /// # Errors
    ///
    /// When they do not fit even if they are as short as they can be.
    pub fn new(assets: &Assets, room: usize) -> Result<Sounds, String> {
        if assets.instruments.is_empty() {
            return Ok(Sounds::none());
        }
        let struck = || assets.instruments.iter().zip(&assets.ranges);
        let noisy = struck().filter(|(i, range)| matches!(i, Timbre::Noise) && range.is_some());
        let mut recordings = Vec::new();
        let noise_at = add(&mut recordings, &noise(NOISE_SAMPLES), 0);
        let mut taken = 4 * assets.instruments.len() + noisy.count() * NOISES.len() * ENTRY;
        if taken > 4 * assets.instruments.len() {
            taken += recordings.len() * 2;
        } else {
            recordings.clear();
        }
        let room = room.saturating_sub(taken);
        let (zones, quality) = zones::<Mixer>(&assets.instruments, &assets.ranges, room)?;
        let mut entries = |zones: &Vec<Zone<Envelope>>| -> Vec<Entry> {
            let mut entries: Vec<Entry> = zones
                .iter()
                .flat_map(|zone| match &zone.recording {
                    Some(recording) => vec![record(recording, zone.highest, &mut recordings)],
                    None => noises(noise_at),
                })
                .collect();
            if let Some(last) = entries.last_mut() {
                // Bends go farther than notes.
                last.highest = u16::MAX;
            }
            entries
        };
        let instruments = zones.iter().map(&mut entries).collect();
        Ok(Sounds {
            recordings,
            instruments,
            quality,
        })
    }

    /// The bytes that it takes of the memory, beside tables that are always there.
    pub fn used(&self) -> u32 {
        let entries: usize = self
            .instruments
            .iter()
            .map(|all| 4 + all.len() * ENTRY)
            .sum();
        (self.recordings.len() * 2 + entries) as u32
    }

    /// The recordings and the tables that `runtime/sound.s` reads.
    pub fn items(&self) -> Vec<Item> {
        let label = |name: &str| Item::Label(name.into());
        let mut items = vec![Item::Align(8), label("instruments")];
        let mut at = 0;
        for entries in &self.instruments {
            items.push(Item::Word(Value::Symbol("zones".into(), at, Part::Whole)));
            at += (entries.len() * ENTRY) as i32;
        }
        items.push(label("zones"));
        items.extend(self.instruments.iter().flatten().flat_map(Entry::items));
        items.push(label("loudness"));
        items.extend(loudness().map(|level| Item::Word(Value::Number(level as i32))));
        items.extend([
            label("pitches"),
            bytes(pitches()),
            label("recordings"),
            bytes(self.recordings.iter().map(|sample| *sample as u16)),
            Item::Align(8),
        ]);
        items
    }
}

/// Adds a recording that repeats from `repeat`, and returns where it begins.
fn add(recordings: &mut Vec<i16>, samples: &[f32], repeat: usize) -> usize {
    let start = recordings.len();
    let whole = |sample: &f32| (sample * FULL).round() as i16;
    recordings.extend(samples.iter().map(whole));
    let after = samples[repeat..].iter().cycle();
    recordings.extend(after.take(BEYOND).map(whole));
    start
}

fn record(recording: &Recording<Envelope>, highest: u16, recordings: &mut Vec<i16>) -> Entry {
    let [first, turn, then] = recording.envelope.words();
    Entry {
        highest,
        offset: recording.offset,
        quieter: 0,
        start: add(recordings, &recording.samples, recording.repeat),
        samples: recording.samples.len(),
        repeats: recording.samples.len() - recording.repeat,
        envelope: [first, turn, then, envelope::fall(recording.release)],
    }
}

/// The entries of noise, one for each of [`NOISES`].
fn noises(start: usize) -> Vec<Entry> {
    let [first, turn, then] = <Envelope as rivet_record::Envelope>::HELD.words();
    let release = envelope::fall(envelope::release(0.003));
    let entry = |(highest, quieter): (u16, u16)| Entry {
        highest,
        offset: UNCHANGED as i16 - noise_pitch(RATE),
        quieter,
        start,
        samples: NOISE_SAMPLES,
        repeats: NOISE_SAMPLES,
        envelope: [first, turn, then, release],
    };
    NOISES.map(entry).into()
}

/// What the runtime has to know.
pub fn constants() -> [(&'static str, u32); 6] {
    [
        ("CLOCKS", CLOCKS),
        ("CHUNK", CHUNK as u32),
        ("ENTRY_BYTES", ENTRY as u32),
        ("OCTAVE", OCTAVE.into()),
        ("TOP_OCTAVE", TOP.into()),
        ("FASTEST", (FASTEST as u32) << 15),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitches_and_volumes_fit_their_words() {
        let pitches: Vec<u16> = pitches().collect();
        assert_eq!(pitches.len(), usize::from(OCTAVE));
        assert!(pitches.is_sorted());
        let above = f64::from(TOP * OCTAVE - UNCHANGED) / f64::from(OCTAVE);
        assert_eq!(pitches[0], (8192.0 * above.exp2()).round() as u16);
        let loudness = loudness();
        assert!(loudness.is_sorted() && loudness[0] == 0 && loudness[15] <= i32::MAX as u32);
    }

    #[test]
    fn a_recording_goes_on_beyond_its_end() {
        let mut all = vec![7; 3];
        let start = add(&mut all, &[0.1, 0.2, 0.3, 0.4], 2);
        assert_eq!((start, all.len()), (3, 3 + 4 + BEYOND));
        assert_eq!(all[3..11], [2000, 4000, 6000, 8000, 6000, 8000, 6000, 8000]);
    }

    #[test]
    fn an_entry_is_as_long_as_the_runtime_thinks() {
        let entry = &noises(0)[0];
        let linked = rivet_mips::link(
            [Item::Label("recordings".into())]
                .into_iter()
                .chain(entry.items())
                .collect(),
            0,
            rivet_mips::Processor::Vr4300,
        );
        assert_eq!(linked.expect("it links").bytes.len(), ENTRY);
    }
}
