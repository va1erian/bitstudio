//! Envelopes that take the course of those in the Super Nintendo's sound
//! processor (fullsnes, "SNES APU DSP ADSR/Gain Envelope"), without its steps.

use rivet_machine::SAMPLE_RATE;
use rivet_mir::instruments::Envelope as Settings;

/// How many samples of the DSP, at 32 kHz, lie between two steps of an envelope
/// at each rate; rate 0 never steps (fullsnes, same chapter; jgenesis
/// snes-core/src/apu/dsp/tables.rs, `ENVELOPE_RATE`).
const PERIODS: [f32; 32] = [
    f32::INFINITY,
    2048.0,
    1536.0,
    1280.0,
    1024.0,
    768.0,
    640.0,
    512.0,
    384.0,
    320.0,
    256.0,
    192.0,
    160.0,
    128.0,
    96.0,
    80.0,
    64.0,
    48.0,
    40.0,
    32.0,
    24.0,
    20.0,
    16.0,
    12.0,
    10.0,
    8.0,
    6.0,
    5.0,
    4.0,
    3.0,
    2.0,
    1.0,
];

/// The steps of an envelope per sample at `rate`.
fn steps(rate: u8) -> f32 {
    32_000.0 / SAMPLE_RATE as f32 / PERIODS[usize::from(rate & 31)]
}

/// How far a falling envelope moves in one step: a 256th of its level, rounded
/// up to a whole one of 2048 parts.
fn fall(level: f32) -> f32 {
    level / 256.0 + 0.5 / 2048.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Attack,
    Decay,
    Fade,
}

/// Where a note is in its envelope.
#[derive(Clone, Copy, Debug)]
pub(super) struct Envelope {
    phase: Phase,
    /// 0 to 1.
    level: f32,
}

impl Envelope {
    pub(super) const SILENT: Envelope = Envelope {
        phase: Phase::Fade,
        level: 0.0,
    };
    pub(super) const STRUCK: Envelope = Envelope {
        phase: Phase::Attack,
        level: 0.0,
    };

    /// The level after one more sample.
    pub(super) fn next(&mut self, settings: &Settings, held: bool) -> f32 {
        if !held {
            self.level -= fall(self.level) * steps(settings.release);
        } else if self.phase == Phase::Attack {
            // The fastest attack has larger steps.
            let step = if settings.attack == 15 {
                0.5
            } else {
                1.0 / 64.0
            };
            self.level += step * steps(settings.attack * 2 + 1);
            if self.level >= 1.0 {
                self.level = 1.0;
                self.phase = Phase::Decay;
            }
        } else {
            let sustain = f32::from(settings.sustain + 1) / 8.0;
            if self.phase == Phase::Decay && self.level <= sustain {
                self.phase = Phase::Fade;
            }
            let rate = match self.phase {
                Phase::Decay => settings.decay * 2 + 16,
                _ => settings.fade,
            };
            self.level -= fall(self.level) * steps(rate);
        }
        self.level = self.level.max(0.0);
        self.level
    }
}
