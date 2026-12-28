//! The synthesiser: voices of FM, noise and recordings.
//!
//! The FM voices are those of the Mega Drive, sample for sample, through
//! the console's filter. The mix is then brought from that chip's rate to ours.
//! Changes of level are ramped over 1.5 ms, and what a new note cuts off dies
//! away as fast, so that nothing clicks.

mod noise;
mod recorded;

use rivet_fm::{LOUDEST, LowPass, RATE, Voice as Fm};
use rivet_machine::{Resampler, SAMPLE_RATE};
use rivet_mir::Kind;
use rivet_mir::instruments::Timbre;

use noise::Noise;
use recorded::Recorded;

/// The samples produced by one step: 1/60 s.
pub(crate) const FRAME_SAMPLES: usize = SAMPLE_RATE as usize / 60;
/// The level of one voice at full volume. Those of a 2D project come to 1 together; more of
/// them are seldom all that loud, and what is too loud is cut off.
const VOICE_LEVEL: f32 = 1.0 / Kind::Flat.voices() as f32;
const RAMP_SAMPLES: f32 = RATE as f32 * 0.0015;
/// What is left of a cut off note after each sample.
const RESIDUE: f32 = 0.95;

/// What a voice plays its note with.
enum Source {
    Fm(Fm),
    Noise(Noise),
    Recorded(Recorded),
}

struct Voice {
    source: Option<(usize, Source)>,
    held: bool,
    level: f32,
    target: f32,
    /// How far `level` moves per sample.
    slope: f32,
    /// The sample before, and what is left of the note before.
    last: f32,
    residue: f32,
    /// How loud it is on the left and on the right, and how loud it is to be there.
    sides: [f32; 2],
    side_targets: [f32; 2],
}

impl Voice {
    const SILENT: Voice = Voice {
        source: None,
        held: false,
        level: 0.0,
        target: 0.0,
        slope: 0.0,
        last: 0.0,
        residue: 0.0,
        sides: [1.0; 2],
        side_targets: [1.0; 2],
    };

    fn strike(&mut self, number: usize, instrument: &Timbre, pitch: u16) {
        // The envelopes of the chip go on from where the last note left them.
        if self.source.as_ref().is_none_or(|(old, _)| *old != number) {
            let source = match instrument {
                Timbre::Patch(patch) => Source::Fm(Fm::new(patch)),
                Timbre::Noise => Source::Noise(Noise::new()),
                Timbre::Sample(sample) => Source::Recorded(Recorded::new(sample)),
            };
            self.source = Some((number, source));
        }
        self.tune(pitch);
        match &mut self.source {
            Some((_, Source::Fm(voice))) => voice.strike(),
            Some((_, Source::Recorded(recording))) => recording.strike(),
            _ => {}
        }
        self.held = true;
        self.level = self.target;
        self.residue = self.last;
    }

    fn tune(&mut self, pitch: u16) {
        match &mut self.source {
            Some((_, Source::Fm(voice))) => voice.tune(pitch),
            Some((_, Source::Noise(noise))) => noise.tune(pitch),
            Some((_, Source::Recorded(recording))) => recording.tune(pitch),
            None => {}
        }
    }

    fn release(&mut self) {
        self.held = false;
        match &mut self.source {
            Some((_, Source::Fm(voice))) => voice.release(),
            Some((_, Source::Recorded(recording))) => recording.release(),
            // Noise has no envelope that would end it.
            _ => self.go_to(0.0),
        }
    }

    fn go_to(&mut self, target: f32) {
        self.target = target;
        self.slope = (target - self.level).abs() / RAMP_SAMPLES;
    }

    fn sample(&mut self) -> f32 {
        self.residue *= RESIDUE;
        self.level = approach(self.level, self.target, self.slope);
        let value = match &mut self.source {
            Some((_, Source::Fm(voice))) if self.held || !voice.is_over() => {
                voice.sample() as f32 / LOUDEST as f32
            }
            Some((_, Source::Recorded(recording))) if !recording.is_over() => recording.sample(),
            Some((_, Source::Noise(noise))) if self.level > 0.0 => noise.sample(),
            _ => 0.0,
        };
        // The chip cuts off what is too loud for a channel too.
        self.last = (value * self.level).clamp(-1.0, 1.0) + self.residue;
        self.last
    }

    /// The next sample as it is heard on the left and on the right.
    fn sides(&mut self) -> [f32; 2] {
        let sample = self.sample();
        for (side, target) in self.sides.iter_mut().zip(self.side_targets) {
            *side = approach(*side, target, 1.0 / RAMP_SAMPLES);
        }
        self.sides.map(|side| sample * side)
    }
}

fn approach(value: f32, goal: f32, step: f32) -> f32 {
    if value < goal {
        (value + step).min(goal)
    } else {
        (value - step).max(goal)
    }
}

pub(crate) struct Synth {
    instruments: Vec<Timbre>,
    voices: Vec<Voice>,
    /// One for each side.
    filters: [LowPass; 2],
    resampler: Resampler,
}

impl Synth {
    /// One with the voices of a kind of project.
    pub(crate) fn new(instruments: &[Timbre], kind: Kind) -> Synth {
        Synth {
            instruments: instruments.to_vec(),
            voices: (0..kind.voices()).map(|_| Voice::SILENT).collect(),
            filters: Default::default(),
            resampler: Resampler::new(RATE),
        }
    }

    /// How many instruments there are.
    pub(crate) fn instruments(&self) -> usize {
        self.instruments.len()
    }

    /// How many voices there are.
    pub(crate) fn voices(&self) -> usize {
        self.voices.len()
    }

    /// Lets go of the note of voice `index`.
    pub(crate) fn release(&mut self, index: usize) {
        self.voices[index].release();
    }

    /// Strikes a note on voice `index`, or changes the one it holds. Each
    /// volume step from 15 down is 2 dB quieter. The volume is as
    /// [`HalOp::Voice`](rivet_mir::HalOp::Voice) has it.
    pub(crate) fn play(&mut self, index: usize, instrument: usize, pitch: u16, volume: u8) {
        let voice = &mut self.voices[index];
        let volume = (volume & 15).saturating_sub(volume >> 4);
        let gain = match volume {
            0 => 0.0,
            _ => 10.0f32.powf(-f32::from(15 - volume) / 10.0),
        };
        voice.go_to(gain);
        if voice.held {
            voice.tune(pitch);
        } else {
            voice.strike(instrument, &self.instruments[instrument], pitch);
        }
    }

    /// How loud voice `index` is on the left and on the right, as
    /// [`HalOp::Sides`](rivet_mir::HalOp::Sides) has it.
    pub(crate) fn set_sides(&mut self, index: usize, sides: [u16; 2]) {
        self.voices[index].side_targets = sides.map(|side| f32::from(side.min(256)) / 256.0);
    }

    /// Appends one step's worth of stereo samples.
    pub(crate) fn render(&mut self, out: &mut impl Extend<[f32; 2]>) {
        let (voices, filters) = (&mut self.voices, &mut self.filters);
        let mut mix = || {
            let sides = voices.iter_mut().map(Voice::sides);
            let sums = sides.fold([0.0; 2], |sums: [f32; 2], sides| {
                [sums[0] + sides[0], sums[1] + sides[1]]
            });
            let [left, right] = &mut *filters;
            let filtered = [(left, sums[0]), (right, sums[1])]
                .map(|(filter, sum)| filter.next(f64::from(sum * VOICE_LEVEL)) as f32);
            Some(filtered)
        };
        let next = |_| self.resampler.next(&mut mix);
        let samples = (0..FRAME_SAMPLES).filter_map(next);
        out.extend(samples.map(|sides| sides.map(|side| side.clamp(-1.0, 1.0))));
    }
}
