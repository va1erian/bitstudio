//! The synthesiser: six voices of FM, noise and recordings.
//!
//! The FM voices are those of the Mega Drive, sample for sample, through
//! the console's filter. The mix is then brought from that chip's rate to ours. Changes of level are ramped over
//! 1.5 ms, and what a new note cuts off dies away as fast, so that nothing
//! clicks.

mod noise;
mod rate;
mod recorded;

use rivet_fm::{LOUDEST, LowPass, RATE, Voice as Fm};
use rivet_machine::SAMPLE_RATE;
use rivet_mir::instruments::Timbre;

use noise::Noise;
use rate::Resampler;
use recorded::Recorded;

pub(crate) const VOICES: usize = 6;
/// The samples produced by one step: 1/60 s.
pub(crate) const FRAME_SAMPLES: usize = SAMPLE_RATE as usize / 60;
/// The level of one voice at full volume; six of them come to 1.
const VOICE_LEVEL: f32 = 1.0 / VOICES as f32;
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
    voices: [Voice; VOICES],
    filter: LowPass,
    resampler: Resampler,
}

impl Synth {
    pub(crate) fn new(instruments: &[Timbre]) -> Synth {
        Synth {
            instruments: instruments.to_vec(),
            voices: [Voice::SILENT; VOICES],
            filter: LowPass::default(),
            resampler: Resampler::new(),
        }
    }

    /// How many instruments there are.
    pub(crate) fn instruments(&self) -> usize {
        self.instruments.len()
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

    /// Appends one step's worth of stereo samples.
    pub(crate) fn render(&mut self, out: &mut impl Extend<[f32; 2]>) {
        let (voices, filter) = (&mut self.voices, &mut self.filter);
        let mut mix = || {
            let sum: f32 = voices.iter_mut().map(Voice::sample).sum();
            filter.next(f64::from(sum * VOICE_LEVEL)) as f32
        };
        out.extend((0..FRAME_SAMPLES).map(|_| {
            let sample = self.resampler.next(&mut mix).clamp(-1.0, 1.0);
            [sample, sample]
        }));
    }
}
