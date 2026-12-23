//! The synthesiser: six voices of wavetables and noise.
//!
//! A table holds each wave several times, with fewer harmonics for higher
//! notes, so that none comes out above what the samples can hold. A note goes
//! from wave to wave smoothly. Changes of level are ramped over 1.5 ms, and
//! what a new note cuts off dies away as fast, so that nothing clicks.

mod envelope;
mod table;

use rivet_machine::SAMPLE_RATE;
use rivet_mir::instruments::{WaveInstrument, WaveSource};

use envelope::Envelope;
use table::{Bank, Place};

pub(crate) const VOICES: usize = 6;
/// The samples produced by one step: 1/60 s.
pub(crate) const FRAME_SAMPLES: usize = SAMPLE_RATE as usize / 60;
/// The level of one voice at full volume; six of them stay below 1.
const VOICE_LEVEL: f32 = 0.15;
const RAMP_SAMPLES: f32 = SAMPLE_RATE as f32 * 0.0015;
/// What is left of a cut off note after each sample.
const RESIDUE: f32 = 0.95;
/// MIDI note 127, times 16.
const MAX_PITCH: u16 = 127 * 16;
/// The noise generator's clock, as a multiple of the pitch's frequency.
const NOISE_CLOCKS_PER_CYCLE: f64 = 32.0;
/// The level of noise, which is as loud beside the waves as it is beside the
/// FM channels of a Mega Drive.
const NOISE_LEVEL: f32 = 0.4;

/// An instrument ready to be played.
struct Sound {
    envelope: rivet_mir::instruments::Envelope,
    /// Its waves; noise has none.
    bank: Option<Bank>,
}

/// A shift register of 15 bits.
struct Noise {
    bits: u16,
    /// The fraction of a clock accumulated.
    clock: f64,
}

struct Voice {
    instrument: usize,
    held: bool,
    envelope: Envelope,
    place: Place,
    noise: Noise,
    /// Cycles of the note per sample.
    step: f64,
    level: f32,
    target: f32,
    /// How far `level` moves per sample.
    slope: f32,
    /// The sample before, and what is left of the note before.
    last: f32,
    residue: f32,
}

impl Voice {
    fn new() -> Voice {
        Voice {
            instrument: 0,
            held: false,
            envelope: Envelope::SILENT,
            place: Place::default(),
            noise: Noise {
                bits: 1,
                clock: 0.0,
            },
            step: 0.0,
            level: 0.0,
            target: 0.0,
            slope: 0.0,
            last: 0.0,
            residue: 0.0,
        }
    }

    fn strike(&mut self, instrument: usize) {
        self.instrument = instrument;
        self.held = true;
        self.envelope = Envelope::STRUCK;
        self.place = Place::default();
        self.level = self.target;
        self.residue = self.last;
    }

    fn sample(&mut self, sounds: &[Sound]) -> f32 {
        self.residue *= RESIDUE;
        let Some(sound) = sounds.get(self.instrument) else {
            return 0.0;
        };
        self.last = self.residue;
        let envelope = self.envelope.next(&sound.envelope, self.held);
        if envelope > 0.0 {
            self.level = approach(self.level, self.target, self.slope);
            let value = match &sound.bank {
                Some(bank) => bank.sample(&mut self.place, self.step),
                None => self.noise.sample(self.step),
            };
            self.last += value * envelope * self.level;
        }
        self.last
    }
}

impl Noise {
    /// Clocked according to the pitch, and averaged over the clocks that fall
    /// within one sample.
    fn sample(&mut self, step: f64) -> f32 {
        self.clock += step * NOISE_CLOCKS_PER_CYCLE;
        let clocks = self.clock as u32;
        self.clock -= f64::from(clocks);
        if clocks == 0 {
            return self.output();
        }
        let mut sum = 0.0;
        for _ in 0..clocks {
            let bit = (self.bits ^ (self.bits >> 1)) & 1;
            self.bits = (self.bits >> 1) | (bit << 14);
            sum += self.output();
        }
        sum / clocks as f32
    }

    fn output(&self) -> f32 {
        if self.bits & 1 == 0 {
            NOISE_LEVEL
        } else {
            -NOISE_LEVEL
        }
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
    sounds: Vec<Sound>,
    voices: [Voice; VOICES],
}

impl Synth {
    pub(crate) fn new(instruments: &[WaveInstrument]) -> Synth {
        let sound = |instrument: &WaveInstrument| Sound {
            envelope: instrument.envelope,
            bank: match &instrument.source {
                WaveSource::Noise => None,
                WaveSource::Table(table) => Some(Bank::new(table)),
            },
        };
        Synth {
            sounds: instruments.iter().map(sound).collect(),
            voices: std::array::from_fn(|_| Voice::new()),
        }
    }

    /// How many instruments there are.
    pub(crate) fn instruments(&self) -> usize {
        self.sounds.len()
    }

    /// Lets go of the note of voice `index`.
    pub(crate) fn release(&mut self, index: usize) {
        self.voices[index].held = false;
    }

    /// Strikes a note on voice `index`, or changes the one it holds. Each
    /// volume step from 15 down is 2 dB quieter.
    pub(crate) fn play(&mut self, index: usize, instrument: usize, pitch: u16, volume: u8) {
        let voice = &mut self.voices[index];
        let note = f64::from(pitch.min(MAX_PITCH)) / 16.0;
        voice.step = 440.0 * ((note - 69.0) / 12.0).exp2() / f64::from(SAMPLE_RATE);
        voice.target = VOICE_LEVEL * 10.0f32.powf(-f32::from(15 - volume.min(15)) / 10.0);
        if !voice.held {
            voice.strike(instrument);
        }
        voice.slope = (voice.target - voice.level).abs() / RAMP_SAMPLES;
    }

    /// Appends one step's worth of stereo samples.
    pub(crate) fn render(&mut self, out: &mut impl Extend<[f32; 2]>) {
        let Synth { sounds, voices } = self;
        out.extend((0..FRAME_SAMPLES).map(|_| {
            let mix: f32 = voices.iter_mut().map(|v| v.sample(sounds)).sum();
            [mix, mix]
        }));
    }
}
