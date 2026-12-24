//! Four operators and how they are connected.

use std::sync::LazyLock;

use rivet_mir::instruments::{FmPatch, bent_by, carriers};

use crate::envelope::{Envelope, SILENT};
use crate::phase::Frequency;

/// The most an operator gives, and a channel of the chip: what comes to more is
/// cut off there.
pub const LOUDEST: i32 = 8191;

/// The attenuation of half a sine, in 256ths of a halving (jgenesis
/// genesis-components/src/ym2612.rs, `phase_to_attenuation`).
static SINE: LazyLock<[u16; 512]> = LazyLock::new(|| {
    std::array::from_fn(|at| {
        let quarter = if at < 256 { at } else { 511 - at };
        let part = (2 * quarter + 1) as f64 / 512.0;
        let sine = (part * std::f64::consts::FRAC_PI_2).sin();
        (-sine.log2() * 256.0).round() as u16
    })
});

/// The amplitudes that go with the fractions of a halving (`same file`,
/// `attenuation_to_amplitude`).
static HALVING: LazyLock<[u16; 256]> = LazyLock::new(|| {
    std::array::from_fn(|at| (2048.0 * (-(at as f64 + 1.0) / 256.0).exp2()).round() as u16)
});

fn amplitude(attenuation: u16) -> i32 {
    match attenuation >> 8 {
        halvings @ 0..13 => i32::from(HALVING[usize::from(attenuation & 255)] << 2) >> halvings,
        _ => 0,
    }
}

/// The value of a sine at `phase`, of 10 bits.
fn sine(phase: i32, attenuation: u16) -> i32 {
    if attenuation == SILENT {
        return 0;
    }
    let value = amplitude(SINE[(phase & 511) as usize] + (attenuation << 2));
    if phase & 512 == 0 { value } else { -value }
}

#[derive(Clone, Copy, Debug, Default)]
struct Generator {
    envelope: Envelope,
    /// 20 bits.
    phase: u32,
    step: u32,
    output: i32,
    /// The output before.
    last: i32,
}

/// A voice that plays the notes of a patch.
#[derive(Clone, Debug)]
pub struct Voice {
    patch: FmPatch,
    generators: [Generator; 4],
    /// Which operators bend each, and which are heard.
    bent_by: [u8; 4],
    carriers: u8,
}

impl Voice {
    /// A silent voice.
    pub fn new(patch: &FmPatch) -> Voice {
        Voice {
            patch: patch.clone(),
            generators: Default::default(),
            bent_by: bent_by(patch.algorithm),
            carriers: carriers(patch.algorithm),
        }
    }

    /// Gives it a pitch, in sixteenths of a semitone from MIDI's lowest note.
    pub fn tune(&mut self, pitch: u16) {
        let frequency = Frequency::of(pitch);
        let key_code = frequency.key_code();
        for (generator, operator) in self.generators.iter_mut().zip(&self.patch.operators) {
            generator.step = frequency.step(operator);
            generator.envelope.scale(operator, key_code);
        }
    }

    /// Strikes a note, at the pitch it has.
    pub fn strike(&mut self) {
        for (generator, operator) in self.generators.iter_mut().zip(&self.patch.operators) {
            generator.phase = 0;
            generator.envelope.strike(operator);
        }
    }

    /// Lets the note go.
    pub fn release(&mut self) {
        for generator in &mut self.generators {
            generator.envelope.release();
        }
    }

    /// Whether it is silent and stays so.
    pub fn is_over(&self) -> bool {
        self.generators.iter().all(|g| g.envelope.is_over())
    }

    /// The next sample, [`RATE`](crate::RATE) of them a second. It can come to
    /// more than [`LOUDEST`] if several operators are heard.
    pub fn sample(&mut self) -> i32 {
        for (generator, operator) in self.generators.iter_mut().zip(&self.patch.operators) {
            generator.phase = (generator.phase + generator.step) & 0xF_FFFF;
            generator.envelope.clock(operator);
        }
        let before = self.generators.map(|generator| generator.output);
        let mut sum = 0;
        for at in 0..4 {
            let bend = self.bend(at, &before);
            let attenuation = self.generators[at]
                .envelope
                .attenuation(&self.patch.operators[at]);
            let generator = &mut self.generators[at];
            let phase = (generator.phase >> 10) as i32 + bend;
            generator.last = generator.output;
            generator.output = sine(phase, attenuation);
            if self.carriers >> at & 1 == 1 {
                sum += generator.output;
            }
        }
        sum
    }

    /// What the others, or itself, add to the phase of operator `at`.
    ///
    /// The chip works them out in the order 1, 3, 2, 4, and one that follows
    /// directly on another gets that one's output of the sample before (jgenesis
    /// genesis-components/src/ym2612.rs, `generate_sample`).
    fn bend(&self, at: usize, before: &[i32; 4]) -> i32 {
        if at == 0 {
            let own = self.generators[0];
            return match self.patch.feedback {
                0 => 0,
                feedback => (own.output + own.last) >> (10 - feedback.min(7)),
            };
        }
        let others = (0..at).filter(|other| self.bent_by[at] >> other & 1 == 1);
        let output = |other: usize| match at == 2 || other == 1 {
            true => before[other],
            false => self.generators[other].output,
        };
        others.map(output).sum::<i32>() >> 1
    }
}
