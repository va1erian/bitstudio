//! What the sound chip plays: recordings of the instruments. They have its memory of 512
//! KiB for themselves, but they come there from the program.

mod adpcm;
mod envelope;

use rivet_mips::{Item, Part, Section, Value};
use rivet_mir::assets::Assets;
use rivet_mir::instruments::{NoteRange, Timbre};
use rivet_record::{Chip, Length, Quality, Recording, UNCHANGED, Zone, zones};

use envelope::Envelope;

/// The samples of the chip per second.
const RATE: f64 = 44_100.0;
/// The memory of the chip. It writes into the first part of it itself (psx-spx,
/// `soundprocessingunitspu.md`, "SPU Memory layout").
pub(crate) const CAPACITY: u32 = 0x8_0000;
pub(crate) const OWN: u32 = 0x1000;
/// What is sent to the chip at once.
const PACKET: usize = 64;

/// The chip as the recorder sees it.
struct Spu;

/// From the best to the shortest. All of them are in the program as well, which has more to
/// carry.
const LENGTHS: [Length; 12] = [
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
    Length::new(0.03, 0.02, 5_000.0),
    Length::new(0.03, 0.02, 4_000.0),
];

impl Chip for Spu {
    type Envelope = Envelope;
    const RATE: f64 = RATE;
    /// "SPU ADPCM Pitch" of the same document.
    const FASTEST: f64 = 4.0;
    const BLOCK: usize = adpcm::BLOCK;
    const BYTES: usize = adpcm::BYTES;
    const ZONE_BYTES: usize = 0;
    /// As many as fit.
    const MOST_RECORDINGS: usize = usize::MAX;
    const LENGTHS: &'static [Length] = &LENGTHS;
    /// "4-Point Gaussian Interpolation" of the same document.
    const WEIGHTS: [f64; 33] = [
        -1.0, 0.0, 3.0, 15.0, 39.0, 84.0, 156.0, 266.0, 424.0, 643.0, 935.0, 1312.0, 1789.0,
        2374.0, 3079.0, 3910.0, 4871.0, 5959.0, 7170.0, 8489.0, 9901.0, 11382.0, 12905.0, 14439.0,
        15948.0, 17396.0, 18746.0, 19959.0, 21004.0, 21848.0, 22467.0, 22842.0, 22963.0,
    ];

    fn release(seconds: f64) -> u8 {
        envelope::release(seconds)
    }
}

/// `PITCH` for a recording that is played as it is, and the most there is.
const AS_IT_IS: u16 = 0x1000;
const FASTEST: u16 = 0x3FFF;
/// The pitches of an octave.
const OCTAVE: u16 = 192;
/// The octave that the table of pitches is for. Those below have halves of it.
const TOP: u16 = 7;

/// The register for each volume, about 2 dB apart. A voice at its loudest has a sixth of
/// what comes out of the console, as on a PC, whose voices are as loud as
/// [`adpcm`]'s recordings times 2.7.
fn loudness() -> [u16; 16] {
    const LOUDEST: f64 = 0x3FFF as f64 * 32_768.0 / 12_000.0 / 6.0;
    let steps = |level: usize| (15 - level) as f64;
    std::array::from_fn(|level| match level {
        0 => 0,
        _ => (LOUDEST * 10f64.powf(-steps(level) / 10.0)).round() as u16,
    })
}

/// `PITCH` for each sixteenth of a semitone of the octave [`TOP`].
fn pitches() -> impl Iterator<Item = u16> {
    (TOP * OCTAVE..(TOP + 1) * OCTAVE).map(|pitch| {
        let octaves = (f64::from(pitch) - f64::from(UNCHANGED)) / f64::from(OCTAVE);
        (f64::from(AS_IT_IS) * octaves.exp2()).round() as u16
    })
}

/// The blocks of noise that repeat: two thirds of a second of it at most.
const NOISE_BLOCKS: usize = 1024;
/// How loud it is, as on a PC.
const NOISE_LEVEL: f32 = 0.4;
/// The pitch at which a PC makes as many samples of noise as the chip has: 32 for each
/// period of the note.
const NOISE_AS_IT_IS: i16 = 1420;

/// Noise as a shift register of 15 bits makes it, as on a PC.
fn noise() -> Vec<u8> {
    let mut bits = 1u16;
    let mut next = || {
        let bit = (bits ^ (bits >> 1)) & 1;
        bits = bits >> 1 | bit << 14;
        if bits & 1 == 0 {
            NOISE_LEVEL
        } else {
            -NOISE_LEVEL
        }
    };
    let samples: Vec<f32> = (0..NOISE_BLOCKS * adpcm::BLOCK).map(|_| next()).collect();
    adpcm::encode(&samples, 0)
}

/// How the notes up to one are played, as `runtime/sound.s` reads it.
struct Entry {
    highest: u16,
    offset: i16,
    /// Where the recording begins, in eights of bytes.
    start: u16,
    envelope: [u16; 2],
    fastest: u16,
    /// Steps of volume.
    quieter: u16,
}

/// The bytes of an [`Entry`].
const ENTRY: usize = 16;

impl Entry {
    fn bytes(&self) -> [u8; ENTRY] {
        let [first, second] = self.envelope;
        let halves = [
            self.highest,
            self.offset as u16,
            self.start,
            first,
            second,
            self.fastest,
            self.quieter,
            0,
        ];
        let mut bytes = [0; ENTRY];
        for (to, half) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(halves) {
            *to = half.to_le_bytes();
        }
        bytes
    }
}

/// The sounds of a program.
pub(crate) struct Sounds {
    /// What goes to the chip, from [`OWN`] on.
    recordings: Vec<u8>,
    /// How each instrument plays its notes.
    instruments: Vec<Vec<Entry>>,
    /// How good the recordings are, if there are any.
    pub quality: Option<Quality>,
}

/// The most bytes that the tables of these instruments take in the program.
pub(crate) fn table_bytes(assets: &Assets) -> u32 {
    let entries = |range: &Option<NoteRange>| {
        let parts = range.map_or(0, |range| range.parts().len());
        parts.max(NOISES.len())
    };
    let entries: usize = assets.ranges.iter().map(entries).sum();
    (assets.ranges.len() * 4 + entries * ENTRY) as u32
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

    /// Records the instruments, in at most `room` bytes of the program.
    ///
    /// # Errors
    ///
    /// When they do not fit even if they are as short as they can be.
    pub fn new(assets: &Assets, room: usize) -> Result<Sounds, String> {
        // Without a note to play, a voice repeats silence.
        let mut recordings = adpcm::encode(&[0.0; adpcm::BLOCK], 0);
        let struck = || assets.instruments.iter().zip(&assets.ranges);
        let noisy = struck().any(|(i, range)| matches!(i, Timbre::Noise) && range.is_some());
        let noise_at = place(&recordings);
        if noisy {
            recordings.extend(noise());
        }
        let room = room.min((CAPACITY - OWN) as usize);
        let room = room.saturating_sub(recordings.len() + PACKET);
        let (zones, quality) = zones::<Spu>(&assets.instruments, &assets.ranges, room)?;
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
        recordings.resize(recordings.len().next_multiple_of(PACKET), 0);
        Ok(Sounds {
            recordings,
            instruments,
            quality,
        })
    }

    /// The bytes that it takes of the chip's memory.
    pub fn used(&self) -> u32 {
        self.recordings.len() as u32
    }

    /// The tables that `runtime/sound.s` reads.
    pub fn tables(&self) -> Vec<Item> {
        let mut at = 0;
        let mut starts = Vec::new();
        for entries in &self.instruments {
            starts.push(Item::Word(Value::Symbol("zones".into(), at, Part::Whole)));
            at += (entries.len() * ENTRY) as i32;
        }
        let entries = self.instruments.iter().flatten();
        let halves =
            |halves: Vec<u16>| Item::Bytes(halves.into_iter().flat_map(u16::to_le_bytes).collect());
        let mut items = vec![label("instruments")];
        items.extend(starts);
        items.extend([
            label("zones"),
            Item::Bytes(entries.flat_map(Entry::bytes).collect()),
            label("loudness"),
            halves(loudness().to_vec()),
            label("pitches"),
            halves(pitches().collect()),
        ]);
        items
    }

    /// What is sent to the chip at the start.
    pub fn uploads(&self) -> [Item; 4] {
        [
            Item::Section(Section::Start),
            label("recordings"),
            Item::Bytes(self.recordings.clone()),
            label("recordings_end"),
        ]
    }
}

fn label(name: &str) -> Item {
    Item::Label(name.into())
}

/// Where the next recording will be in the chip's memory, as it counts.
fn place(recordings: &[u8]) -> u16 {
    ((OWN as usize + recordings.len()) / 8) as u16
}

fn record(recording: &Recording<Envelope>, highest: u16, recordings: &mut Vec<u8>) -> Entry {
    let start = place(recordings);
    recordings.extend(adpcm::encode(&recording.samples, recording.repeat));
    Entry {
        highest,
        offset: recording.offset,
        start,
        envelope: recording.envelope.registers(recording.release),
        fastest: FASTEST,
        quieter: 0,
    }
}

/// The highest pitches of noise that is so many steps quieter. A PC lets less of it through
/// the higher it is, and this was measured to come within 2 decibels of it.
const NOISES: [(u16, u16); 6] = [
    (1200, 0),
    (1296, 1),
    (1424, 2),
    (1616, 3),
    (1680, 4),
    (u16::MAX, 5),
];

/// The entries of noise, one for each of [`NOISES`].
fn noises(start: u16) -> Vec<Entry> {
    let entry = |(highest, quieter): (u16, u16)| Entry {
        highest,
        offset: UNCHANGED as i16 - NOISE_AS_IT_IS,
        start,
        envelope: <Envelope as rivet_record::Envelope>::HELD.registers(envelope::release(0.002)),
        fastest: AS_IT_IS,
        quieter,
    };
    NOISES.map(entry).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitches_and_volumes_fit_their_registers() {
        let pitches: Vec<u16> = pitches().collect();
        assert_eq!(pitches.len(), usize::from(OCTAVE));
        assert!(pitches.is_sorted());
        // An octave holds twice as many, and at the lowest place of the table a recording
        // is played by as much faster as the table begins above it.
        let above = f64::from(TOP * OCTAVE - UNCHANGED) / f64::from(OCTAVE);
        assert_eq!(pitches[0], (4096.0 * above.exp2()).round() as u16);
        let loudness = loudness();
        assert!(loudness.is_sorted() && loudness[0] == 0 && loudness[15] <= 0x3FFF);
    }

    #[test]
    fn noise_is_as_long_as_said_and_repeats() {
        let noise = noise();
        assert_eq!(noise.len(), NOISE_BLOCKS * adpcm::BYTES);
        assert_eq!([noise[1], noise[noise.len() - 15]], [4, 3]);
    }
}
