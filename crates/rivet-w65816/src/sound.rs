//! Tables the sound runtime reads, generated at build time.

use crate::samples::{Envelope, UNCHANGED, Zones};

/// Voice volume per level, about 2 dB apart, as a DSP `VOL` value.
pub(crate) const VOLUMES: [u16; 16] = [0, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 64, 80];

/// The highest value of a DSP `PITCH` register, for four times as fast as recorded
/// (fullsnes, "SNES APU DSP BRR Pitch").
const FASTEST: f64 = 16_383.0;

/// DSP pitch for each sixteenth of a semitone, from what a pitch and the offset of
/// a recording come to.
pub(crate) fn pitches() -> impl Iterator<Item = u16> {
    (0..2048).map(|i| {
        let octaves = f64::from(i - i32::from(UNCHANGED)) / 192.0;
        (4096.0 * octaves.exp2()).round().min(FASTEST) as u16
    })
}

/// The bytes of a zone.
const RECORD: u16 = 16;

/// The zones of all instruments, as `runtime/sound.s` describes them, and where
/// those of each instrument begin.
pub(crate) fn instruments(instruments: &Zones) -> (Vec<u16>, Vec<u16>) {
    let mut sample = 0;
    let (mut records, mut firsts) = (Vec::new(), Vec::new());
    for zones in instruments {
        firsts.push((records.len() * 2) as u16);
        for (number, zone) in zones.iter().enumerate() {
            // Slides may leave the notes that are written.
            let last = number + 1 == zones.len();
            let highest = if last { u16::MAX } else { zone.highest };
            let record = match &zone.recording {
                Some(recording) => {
                    sample += 1;
                    [
                        u16::from_le_bytes(recording.envelope.registers()),
                        recording.release.into(),
                        sample - 1,
                        recording.offset as u16,
                        highest,
                        0,
                    ]
                }
                // Noise plays over any sample. Its GAIN: fall in 2 ms.
                None => {
                    let held = u16::from_le_bytes(Envelope::HELD.registers());
                    [held, 0x9F, 0, 0, highest, 1]
                }
            };
            records.extend(record);
            records.resize(records.len().next_multiple_of(usize::from(RECORD / 2)), 0);
        }
    }
    (records, firsts)
}

/// The DSP writes made once at boot, as `value << 8 | register`.
pub(crate) fn dsp_init() -> Vec<u16> {
    let word = |register: u8, value: u8| u16::from(value) << 8 | u16::from(register);
    let mut writes = vec![
        word(0x6C, 0x20), // FLG: unmuted, echo writes off
        word(0x5C, 0xFF), // KOF all
        word(0x2D, 0),    // PMON
        word(0x3D, 0),    // NON
        word(0x4D, 0),    // EON
        word(0x5D, 0x03), // DIR: the directory at $0300
        word(0x0C, 0x60), // main volume left and right
        word(0x1C, 0x60),
        word(0x2C, 0), // echo volume
        word(0x3C, 0),
    ];
    for voice in 0..6 {
        let base = voice << 4;
        // Silent: ADSR off, and a gain of 0.
        writes.extend([(5, 0), (7, 0), (4, 0), (2, 0), (3, 0)].map(|(r, v)| word(base + r, v)));
    }
    writes.push(word(0x5C, 0));
    writes
}
