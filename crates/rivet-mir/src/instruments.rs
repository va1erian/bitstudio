//! Instruments: what a voice plays its notes with.
//!
//! Each machine has its own kind. The Mega Drive synthesizes with a
//! [`FmInstrument`]; the Super Nintendo and the PC play a [`WaveInstrument`],
//! with the envelopes of the Super Nintendo's sound processor on both.

/// The most waves the instruments of a program have together: the sample
/// directory of the Super Nintendo has 256 entries, and each wave takes four.
pub const MAX_WAVES: usize = 64;

/// The most harmonics of a wave. The Super Nintendo's 64 samples hold the first
/// 31; the PC plays them all, as far as they can be heard.
pub const MAX_HARMONICS: usize = 63;

/// The loudest a harmonic can be.
pub const MAX_LEVEL: u8 = 99;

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

/// An instrument of the Mega Drive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FmInstrument {
    /// The noise generator of the PSG beside the FM chip.
    Noise,
    /// An FM voice.
    Patch(FmPatch),
}

/// How the loudness of a note develops, in the terms of the Super Nintendo's
/// `ADSR` and `GAIN` registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Envelope {
    /// How fast a note starts, 0..=15.
    pub attack: u8,
    /// How fast it falls to `sustain`, 0..=7.
    pub decay: u8,
    /// Where it falls to, in eighths of the full level less one, 0..=7.
    pub sustain: u8,
    /// How fast it goes on falling from there, 0..=31; 0 holds.
    pub fade: u8,
    /// How fast it ends once let go, 1..=31.
    pub release: u8,
}

/// Waves that a note goes through while it sounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wavetable {
    /// The level of each harmonic of each wave, up to [`MAX_LEVEL`].
    pub waves: Vec<Vec<u8>>,
    /// How many periods of the note a wave is long: 1, 2 or 4. The note itself
    /// is then the harmonic of that number, and the others lie between and
    /// below its own.
    pub cycles: u8,
    /// The frames each wave lasts.
    pub sweep: u8,
    /// The wave that follows the last one.
    pub repeat_from: u8,
}

/// What a [`WaveInstrument`] sounds with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaveSource {
    /// Noise, brighter for higher notes.
    Noise,
    /// Waves.
    Table(Wavetable),
}

/// An instrument of the Super Nintendo and the PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaveInstrument {
    /// The development of its loudness.
    pub envelope: Envelope,
    /// Its sound.
    pub source: WaveSource,
}

impl Wavetable {
    /// Whether every value is within its limits.
    pub fn is_valid(&self) -> bool {
        let wave_ok = |wave: &Vec<u8>| {
            wave.len() <= MAX_HARMONICS
                && wave.iter().all(|&level| level <= MAX_LEVEL)
                && wave.iter().any(|&level| level > 0)
        };
        matches!(self.cycles, 1 | 2 | 4)
            && self.sweep > 0
            && usize::from(self.repeat_from) < self.waves.len()
            && self.waves.iter().all(wave_ok)
    }

    /// The octaves that a wave of [`Self::cycles`] periods lies below its note.
    pub fn octaves_below(&self) -> u32 {
        u32::from(self.cycles).trailing_zeros()
    }

    /// Each wave as `length` samples with no more than `harmonics` harmonics.
    /// All begin at 0, so that one can follow another without a click, and the
    /// highest peak of the whole table is 1.
    pub fn render(&self, length: usize, harmonics: usize) -> Vec<Vec<f32>> {
        const FINE: usize = 512;
        let peak = |wave: &Vec<u8>| {
            let samples = sum_of_sines(wave, FINE, MAX_HARMONICS);
            samples
                .into_iter()
                .fold(0.0, |max: f32, s| max.max(s.abs()))
        };
        let highest = self
            .waves
            .iter()
            .map(peak)
            .fold(f32::MIN_POSITIVE, f32::max);
        let scaled = |wave: &Vec<u8>| {
            let samples = sum_of_sines(wave, length, harmonics);
            samples.into_iter().map(|s| s / highest).collect()
        };
        self.waves.iter().map(scaled).collect()
    }
}

/// Harmonics that all rise together make a narrow, high peak, which leaves the
/// wave quiet. The signs of a Rudin-Shapiro sequence spread it, and change
/// nothing that is heard.
fn sign(harmonic: usize) -> f32 {
    let pairs = (harmonic & (harmonic >> 1)).count_ones();
    if pairs.is_multiple_of(2) { 1.0 } else { -1.0 }
}

fn sum_of_sines(wave: &[u8], length: usize, harmonics: usize) -> Vec<f32> {
    let step = std::f32::consts::TAU / length as f32;
    let sine: Vec<f32> = (0..length).map(|i| (i as f32 * step).sin()).collect();
    let at = |i: usize| {
        let heard = (1..).zip(wave).take(harmonics);
        let part = |(n, &level)| sign(n) * f32::from(level) * sine[i * n % length];
        heard.map(part).sum()
    };
    (0..length).map(at).collect()
}

impl WaveInstrument {
    /// Whether every value is within its limits.
    pub fn is_valid(&self) -> bool {
        let e = &self.envelope;
        e.attack < 16
            && e.decay < 8
            && e.sustain < 8
            && e.fade < 32
            && (1..32).contains(&e.release)
            && match &self.source {
                WaveSource::Noise => true,
                WaveSource::Table(table) => table.is_valid(),
            }
    }

    /// Its waves, if it has any.
    pub fn table(&self) -> Option<&Wavetable> {
        match &self.source {
            WaveSource::Noise => None,
            WaveSource::Table(table) => Some(table),
        }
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

    fn table(waves: &[&[u8]]) -> Wavetable {
        Wavetable {
            waves: waves.iter().map(|w| w.to_vec()).collect(),
            cycles: 1,
            sweep: 1,
            repeat_from: 0,
        }
    }

    #[test]
    fn waves_begin_at_zero_and_share_one_scale() {
        let rendered = table(&[&[99, 50, 33], &[40]]).render(64, 31);
        let peak = |w: &[f32]| w.iter().fold(0.0f32, |max, s| max.max(s.abs()));
        assert!(rendered.iter().all(|w| w[0] == 0.0));
        assert!((0.97..=1.0).contains(&peak(&rendered[0])));
        assert!(peak(&rendered[1]) < 0.4, "quieter waves stay quieter");
    }

    #[test]
    fn harmonics_above_the_limit_are_left_out() {
        let full = table(&[&[99, 0, 99]]);
        let low = full.render(64, 2);
        assert!(
            (low[0][16] / low[0][8] - 2f32.sqrt()).abs() < 1e-4,
            "a sine"
        );
    }

    #[test]
    fn broken_tables_are_found() {
        assert!(table(&[&[1]]).is_valid());
        assert!(!table(&[]).is_valid());
        assert!(!table(&[&[0]]).is_valid());
        assert!(!table(&[&[100]]).is_valid());
        assert!(!table(&[&[1; 64]]).is_valid());
    }
}
