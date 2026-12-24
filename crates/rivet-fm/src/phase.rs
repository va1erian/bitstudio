//! The frequency of an operator (jgenesis
//! genesis-components/src/ym2612/phase.rs).

use rivet_mir::instruments::Operator;

use crate::{CLOCK, RATE};

/// G#8, the last note the chip can play, as a pitch in sixteenths of a semitone:
/// in the last block, its F-number is just below 2048.
pub const LAST_PITCH: u16 = 116 * 16;

/// The F-number of `note`, a MIDI number with sixteenths, in block 4:
/// `144 * f * 2^20 / clock / 2^3` (YM2612 manual, "Frequency Setting").
pub fn f_number(note: f64) -> u32 {
    let hertz = 440.0 * ((note - 69.0) / 12.0).exp2();
    (144.0 * hertz * f64::from(1u32 << 17) / CLOCK).round() as u32
}

/// What detuning by 1, 2 and 3 adds, by key code.
const DETUNE: [[u8; 3]; 32] = [
    [0, 1, 2],
    [0, 1, 2],
    [0, 1, 2],
    [0, 1, 2],
    [1, 2, 2],
    [1, 2, 3],
    [1, 2, 3],
    [1, 2, 3],
    [1, 2, 4],
    [1, 3, 4],
    [1, 3, 4],
    [1, 3, 5],
    [2, 4, 5],
    [2, 4, 6],
    [2, 4, 6],
    [2, 5, 7],
    [2, 5, 8],
    [3, 6, 8],
    [3, 6, 9],
    [3, 7, 10],
    [4, 8, 11],
    [4, 8, 12],
    [4, 9, 13],
    [5, 10, 14],
    [5, 11, 16],
    [6, 12, 17],
    [6, 13, 19],
    [7, 14, 20],
    [8, 16, 22],
    [8, 16, 22],
    [8, 16, 22],
    [8, 16, 22],
];

/// A frequency as the chip's registers have it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Frequency {
    number: u32,
    block: u32,
}

impl Frequency {
    /// That of a pitch in sixteenths of a semitone, as `write_pitch` of
    /// rivet-m68k/runtime/voice.s sets it.
    pub(crate) fn of(pitch: u16) -> Frequency {
        let pitch = pitch.min(LAST_PITCH);
        let number = f_number(60.0 + f64::from(pitch % 192) / 16.0);
        match pitch / 192 {
            0 => Frequency {
                number: number >> 1,
                block: 0,
            },
            octave @ 1..=8 => Frequency {
                number,
                block: u32::from(octave) - 1,
            },
            _ => Frequency {
                number: number << 1,
                block: 7,
            },
        }
    }

    /// The block and the highest bits of the number (`compute_key_code` in
    /// ym2612.rs).
    pub(crate) fn key_code(self) -> u8 {
        let high = self.number >> 7 & 15;
        let last = match high >> 3 {
            1 => high & 7 != 0,
            _ => high == 7,
        };
        (self.block << 2 | high >> 3 << 1 | u32::from(last)) as u8
    }

    /// What an operator's phase, of 20 bits, goes on by at each sample.
    pub(crate) fn step(self, operator: &Operator) -> u32 {
        let plain = (self.number << self.block) >> 1;
        let detune = match operator.detune.unsigned_abs() {
            0 => 0,
            size => DETUNE[usize::from(self.key_code())][usize::from(size.min(3)) - 1].into(),
        };
        let tuned = match operator.detune < 0 {
            true => plain.wrapping_sub(detune),
            false => plain + detune,
        } & 0x1_FFFF;
        match operator.multiple {
            0 => tuned >> 1,
            multiple => tuned * u32::from(multiple),
        }
    }
}

/// The frequency the chip gives a pitch, which is not quite what was asked for.
pub fn hertz(pitch: u16) -> f64 {
    let Frequency { number, block } = Frequency::of(pitch);
    f64::from((number << block) >> 1) * RATE / f64::from(1 << 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_the_registers_of_the_manual() {
        let a4 = Frequency::of(69 * 16);
        // The manual's table has 1083 for A in block 4, at a clock of 7.67 MHz.
        assert_eq!((a4.number, a4.block), (1083, 4));
        assert_eq!(a4.key_code(), 4 << 2 | 2);
        let last = Frequency::of(u16::MAX);
        assert_eq!(last, Frequency::of(LAST_PITCH));
        assert!(last.number < 2048 && last.block == 7);
        assert!(Frequency::of(0).number > 0);
        assert!((hertz(69 * 16) - 440.0).abs() < 0.3);
    }
}
