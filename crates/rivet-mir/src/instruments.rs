//! Instruments: what a voice plays its notes with.
//!
//! They are written for the FM chip of the Mega Drive. The PC works out the same
//! sound as it goes, and the Super Nintendo plays recordings of it, made when the
//! program is built.

/// One of the four sine generators of an FM voice. The names are those of the
/// language; the YM2612 manual's are in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operator {
    /// How fast a note starts, 0..=31 \[AR\].
    pub attack: u8,
    /// How fast it falls to `sustain`, 0..=31 \[D1R\].
    pub decay: u8,
    /// How far it falls, 0..=15 in steps of 3 dB \[SL\].
    pub sustain: u8,
    /// How fast it goes on falling from there, 0..=31 \[D2R\].
    pub fade: u8,
    /// How fast it ends once let go, 0..=15 \[RR\].
    pub release: u8,
    /// How much quieter than the loudest it is, 0..=127 in steps of 0.75 dB
    /// \[TL\].
    pub level: u8,
    /// Its frequency as a multiple of the note's, 0..=15; 0 is a half \[MUL\].
    pub multiple: u8,
    /// A little higher or lower than that, -3..=3 \[DT1\].
    pub detune: i8,
    /// How much faster the envelope of a high note is, 0..=3 \[KS\].
    pub scaling: u8,
}

/// The settings of an FM voice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FmPatch {
    /// How the operators are connected, 0..=7.
    pub algorithm: u8,
    /// How much the first operator bends its own phase, 0..=7.
    pub feedback: u8,
    /// The operators, in the order of the manual's diagrams.
    pub operators: [Operator; 4],
}

/// Which operators bend the phase of each, by algorithm, a bit each from the
/// first (YM2612 manual, "Algorithm"; jgenesis genesis-components/src/ym2612.rs,
/// `generate_sample`).
const BENT_BY: [[u8; 4]; 8] = [
    [0, 0b0001, 0b0010, 0b0100],
    [0, 0, 0b0011, 0b0100],
    [0, 0, 0b0010, 0b0101],
    [0, 0b0001, 0, 0b0110],
    [0, 0b0001, 0, 0b0100],
    [0, 0b0001, 0b0001, 0b0001],
    [0, 0b0001, 0, 0],
    [0, 0, 0, 0],
];

/// The operators that bend each of the four in an algorithm, a bit each from
/// the first.
pub fn bent_by(algorithm: u8) -> [u8; 4] {
    BENT_BY[usize::from(algorithm & 7)]
}

/// The operators of an algorithm that are heard, a bit each from the first: all
/// that do not bend another.
pub fn carriers(algorithm: u8) -> u8 {
    !bent_by(algorithm).iter().fold(0, |all, bits| all | bits) & 0b1111
}

/// An instrument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FmInstrument {
    /// The noise generator of the machine: on the Mega Drive, that of the PSG
    /// beside the FM chip.
    Noise,
    /// An FM voice.
    Patch(FmPatch),
}

impl Operator {
    fn is_valid(&self) -> bool {
        self.attack < 32
            && self.decay < 32
            && self.sustain < 16
            && self.fade < 32
            && self.release < 16
            && self.level < 128
            && self.multiple < 16
            && (-3..=3).contains(&self.detune)
            && self.scaling < 4
    }
}

impl FmInstrument {
    /// Whether every value is within its limits.
    pub fn is_valid(&self) -> bool {
        match self {
            FmInstrument::Noise => true,
            FmInstrument::Patch(patch) => {
                patch.algorithm < 8
                    && patch.feedback < 8
                    && patch.operators.iter().all(Operator::is_valid)
            }
        }
    }
}

/// The most recordings the instruments of a Super Nintendo program have together:
/// so many short ones always fit in the memory of its sound processor.
pub const MAX_RECORDINGS: usize = 64;

/// The notes that a recording plays, at most: two octaves, in sixteenths of a
/// semitone.
const REACH: u16 = 24 * 16;

/// The notes an instrument is struck at, in sixteenths of a semitone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteRange {
    /// The lowest.
    pub low: u16,
    /// The highest, which is not below that.
    pub high: u16,
}

impl NoteRange {
    /// Only one note.
    pub fn of(pitch: u16) -> NoteRange {
        NoteRange {
            low: pitch,
            high: pitch,
        }
    }

    /// The range with this note too.
    pub fn with(self, pitch: u16) -> NoteRange {
        NoteRange {
            low: self.low.min(pitch),
            high: self.high.max(pitch),
        }
    }

    /// The parts of it that need a recording each, from the lowest.
    pub fn parts(self) -> Vec<NoteRange> {
        let width = self.high.saturating_sub(self.low);
        let count = width / (REACH + 1) + 1;
        let border = |part: u16| (u32::from(width) * u32::from(part) / u32::from(count)) as u16;
        let part = |number| NoteRange {
            low: self.low + border(number) + u16::from(number > 0),
            high: self.low + border(number + 1),
        };
        (0..count).map(part).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_operators_that_are_heard_are_those_of_the_manual() {
        let heard = [
            0b1000, 0b1000, 0b1000, 0b1000, 0b1010, 0b1110, 0b1110, 0b1111,
        ];
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7].map(carriers), heard);
    }

    #[test]
    fn wide_ranges_are_parted_without_gaps() {
        let one = NoteRange::of(900).with(900 + REACH);
        assert_eq!(one.parts(), [one]);
        for width in [REACH + 1, 1000, 95 * 16, u16::MAX - 100] {
            let whole = NoteRange::of(100).with(100 + width);
            let parts = whole.parts();
            assert_eq!(
                (parts[0].low, parts[parts.len() - 1].high),
                (100, 100 + width)
            );
            assert!(parts.iter().all(|p| p.high - p.low <= REACH), "{parts:?}");
            assert!(parts.windows(2).all(|p| p[0].high + 1 == p[1].low));
        }
    }
}
