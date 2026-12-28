//! The tables the driver reads, made at build time.

use rivet_record::{Envelope as _, UNCHANGED};

use crate::samples::{Envelope, Zone};

/// Voice volume per level, about 2 dB apart, as a DSP `VOL` value.
const VOLUMES: [u8; 16] = [0, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 64, 80];

/// The pitches of an octave.
const OCTAVE: u16 = 192;

/// The pitch from which on the DSP would have to play faster than it can: four times
/// as fast as recorded (fullsnes, "SNES APU DSP BRR Pitch").
pub(super) const PITCH_END: u16 = UNCHANGED + 2 * OCTAVE;

/// The octave that the table of pitches is for: it has the highest pitch.
const TOP: u16 = 7;
const _: () = assert!((PITCH_END - 1) / OCTAVE == TOP);

/// How far vibrato moves a note, in sixteenths of its depth; from the seventh on it
/// goes down.
pub(super) const SWINGS: [u8; 10] = [0, 9, 15, 15, 9, 0, 9, 15, 15, 9];

/// What the DSP plays each sixteenth of a semitone of the octave [`TOP`] with, and
/// the octaves below with halves of that: the low bytes, then the high ones.
pub(super) fn pitches() -> (Vec<u8>, Vec<u8>) {
    let pitch = |step: u16| {
        let octaves = (f64::from(TOP * OCTAVE + step) - f64::from(UNCHANGED)) / f64::from(OCTAVE);
        // In the octave itself they end before the fastest one.
        ((4096.0 * octaves.exp2()).round() as u16).to_le_bytes()
    };
    (0..OCTAVE)
        .map(pitch)
        .map(|[low, high]| (low, high))
        .unzip()
}

/// The volumes of recordings, and then those of noise. That swings between the
/// extremes, unlike recordings: three sixteenths are as loud beside them as it is
/// on the other machines.
pub(super) fn volumes() -> Vec<u8> {
    let noise = VOLUMES.map(|volume| volume / 4 - volume / 16);
    [VOLUMES, noise].concat()
}

/// The bytes of a zone, as `runtime/driver.s` describes them.
pub(crate) const ZONE_BYTES: usize = 9;

/// A zone that plays the recording number `sample`, or noise.
pub(super) fn zone(zone: &Zone, highest: u16, sample: u8) -> [u8; ZONE_BYTES] {
    let [low, high] = highest.to_le_bytes();
    match &zone.recording {
        Some(recording) => {
            let [adsr1, adsr2] = recording.envelope.registers();
            let [offset, offset_high] = recording.offset.to_le_bytes();
            let gain = recording.release;
            [
                adsr1,
                adsr2,
                gain,
                sample,
                offset,
                offset_high,
                low,
                high,
                0,
            ]
        }
        // Noise plays over any sample. Its GAIN: fall in 2 ms.
        None => {
            let [adsr1, adsr2] = Envelope::HELD.registers();
            [adsr1, adsr2, 0x9F, 0, 0, 0, low, high, 16]
        }
    }
}

/// The DSP writes made once at the start: register, value.
pub(super) fn dsp_init(directory: u16) -> Vec<u8> {
    let mut writes = vec![
        [0x6C, 0x20], // FLG: unmuted, echo writes off
        [0x5C, 0xFF], // KOF all
        [0x2D, 0],    // PMON
        [0x3D, 0],    // NON
        [0x4D, 0],    // EON
        [0x5D, (directory >> 8) as u8],
        [0x0C, 0x60], // main volume left and right
        [0x1C, 0x60],
        [0x2C, 0], // echo volume
        [0x3C, 0],
    ];
    for voice in 0..6 {
        // Silent: ADSR off, and a gain of 0.
        writes.extend([5, 7, 4, 2, 3].map(|register| [voice << 4 | register, 0]));
    }
    writes.push([0x5C, 0]);
    writes.concat()
}

#[cfg(test)]
mod tests {
    use super::{OCTAVE, PITCH_END, TOP, pitches};

    #[test]
    fn the_highest_pitch_is_one_that_the_dsp_has() {
        let (low, high) = pitches();
        let last = usize::from(PITCH_END - 1 - TOP * OCTAVE);
        let pitch = |at: usize| u16::from_le_bytes([low[at], high[at]]);
        assert!(pitch(last) < 1 << 14 && pitch(last + 1) == 1 << 14);
    }
}
