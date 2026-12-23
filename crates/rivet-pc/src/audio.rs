//! The synthesiser: six voices of steady tones.
//!
//! Square, pulse and saw edges are smoothed with polyBLEP to keep aliasing
//! down; level changes are ramped over 1.5 ms so that they do not click.

use rivet_machine::SAMPLE_RATE;

pub(crate) const VOICES: usize = 6;
/// The samples produced by one step: 1/60 s.
pub(crate) const FRAME_SAMPLES: usize = SAMPLE_RATE as usize / 60;
/// The level of one voice at full volume; six of them stay below 1.
const VOICE_LEVEL: f32 = 0.15;
const RAMP_SAMPLES: f32 = SAMPLE_RATE as f32 * 0.0015;
/// MIDI note 127, times 16.
const MAX_PITCH: u16 = 127 * 16;
const PULSE_DUTY: f64 = 0.25;
/// The noise generator's clock, as a multiple of the pitch's frequency.
const NOISE_CLOCKS_PER_CYCLE: f64 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wave {
    Square,
    Pulse,
    Triangle,
    Saw,
    Noise,
}

impl Wave {
    pub(crate) fn from_number(number: i32) -> Option<Wave> {
        [
            Wave::Square,
            Wave::Pulse,
            Wave::Triangle,
            Wave::Saw,
            Wave::Noise,
        ]
        .get(usize::try_from(number).ok()?)
        .copied()
    }
}

#[derive(Clone, Copy)]
struct Voice {
    /// The wave asked for, and the one still sounding while it fades out.
    wave: Wave,
    sounding: Wave,
    /// Cycles per sample.
    step: f64,
    /// Position within the cycle, 0..1.
    phase: f64,
    level: f32,
    target: f32,
    /// How far `level` moves per sample.
    slope: f32,
    lfsr: u16,
    /// The fraction of a noise clock accumulated.
    clock: f64,
}

impl Voice {
    const SILENT: Voice = Voice {
        wave: Wave::Square,
        sounding: Wave::Square,
        step: 0.0,
        phase: 0.0,
        level: 0.0,
        target: 0.0,
        slope: 0.0,
        lfsr: 1,
        clock: 0.0,
    };

    fn sample(&mut self) -> f32 {
        let changing = self.wave != self.sounding;
        let goal = if changing { 0.0 } else { self.target };
        self.level = approach(self.level, goal, self.slope);
        if self.level == 0.0 && changing {
            self.sounding = self.wave;
            self.slope = self.target / RAMP_SAMPLES;
        }
        if self.level == 0.0 {
            return 0.0;
        }
        let (t, dt) = (self.phase, self.step);
        self.phase = (t + dt).fract();
        let value = match self.sounding {
            Wave::Square => pulse(t, dt, 0.5),
            // Without the offset, a quarter duty cycle would be mostly DC.
            Wave::Pulse => (pulse(t, dt, PULSE_DUTY) + 0.5) * (2.0 / 3.0),
            Wave::Triangle => 1.0 - 4.0 * (t - 0.5).abs(),
            Wave::Saw => 2.0 * t - 1.0 - poly_blep(t, dt),
            Wave::Noise => self.noise(),
        };
        value.clamp(-1.0, 1.0) as f32 * self.level
    }

    /// A 15-bit shift register clocked according to the pitch, averaged over
    /// the clocks that fall within one sample.
    fn noise(&mut self) -> f64 {
        self.clock += self.step * NOISE_CLOCKS_PER_CYCLE;
        let clocks = self.clock as u32;
        self.clock -= f64::from(clocks);
        if clocks == 0 {
            return output(self.lfsr);
        }
        let mut sum = 0.0;
        for _ in 0..clocks {
            let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
            self.lfsr = (self.lfsr >> 1) | (bit << 14);
            sum += output(self.lfsr);
        }
        sum / f64::from(clocks)
    }
}

fn output(lfsr: u16) -> f64 {
    if lfsr & 1 == 0 { 1.0 } else { -1.0 }
}

fn approach(value: f32, goal: f32, step: f32) -> f32 {
    if value < goal {
        (value + step).min(goal)
    } else {
        (value - step).max(goal)
    }
}

fn pulse(t: f64, dt: f64, duty: f64) -> f64 {
    let naive = if t < duty { 1.0 } else { -1.0 };
    naive + poly_blep(t, dt) - poly_blep((t + 1.0 - duty).fract(), dt)
}

/// The correction that rounds off a step of height 2 at phase 0.
fn poly_blep(t: f64, dt: f64) -> f64 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

pub(crate) struct Synth {
    voices: [Voice; VOICES],
}

impl Synth {
    pub(crate) fn new() -> Synth {
        Synth {
            voices: [Voice::SILENT; VOICES],
        }
    }

    /// Sets voice `index` to a tone. Volume 0 is silent and each step from 15
    /// down is 2 dB quieter.
    pub(crate) fn set(&mut self, index: usize, wave: Wave, pitch: u16, volume: u8) {
        let voice = &mut self.voices[index];
        let note = f64::from(pitch.min(MAX_PITCH)) / 16.0;
        voice.step = 440.0 * ((note - 69.0) / 12.0).exp2() / f64::from(SAMPLE_RATE);
        voice.wave = wave;
        voice.target = match volume.min(15) {
            0 => 0.0,
            v => VOICE_LEVEL * 10.0f32.powf(-f32::from(15 - v) / 10.0),
        };
        if voice.level == 0.0 {
            voice.sounding = wave;
        }
        let goal = if voice.sounding == wave {
            voice.target
        } else {
            0.0
        };
        voice.slope = (goal - voice.level).abs() / RAMP_SAMPLES;
    }

    /// Appends one step's worth of stereo samples.
    pub(crate) fn render(&mut self, out: &mut impl Extend<[f32; 2]>) {
        out.extend((0..FRAME_SAMPLES).map(|_| {
            let mix: f32 = self.voices.iter_mut().map(Voice::sample).sum();
            [mix, mix]
        }));
    }
}
