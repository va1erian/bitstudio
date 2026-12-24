//! How the loudness of an operator develops (jgenesis
//! genesis-components/src/ym2612/envelope.rs).

use rivet_mir::instruments::Operator;

/// Silence, in steps of 0.09375 dB below the loudest.
pub(crate) const SILENT: u16 = 0x3FF;

/// The envelopes move on at every third sample.
const DIVIDER: u8 = 3;

/// What an envelope moves by at each of eight steps, for the rates from 48 on;
/// those from 60 on are alike.
const FAST: [[u8; 8]; 13] = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 2, 1, 1, 1, 2],
    [1, 2, 1, 2, 1, 2, 1, 2],
    [1, 2, 2, 2, 1, 2, 2, 2],
    [2, 2, 2, 2, 2, 2, 2, 2],
    [2, 2, 2, 4, 2, 2, 2, 4],
    [2, 4, 2, 4, 2, 4, 2, 4],
    [2, 4, 4, 4, 2, 4, 4, 4],
    [4, 4, 4, 4, 4, 4, 4, 4],
    [4, 4, 4, 8, 4, 4, 4, 8],
    [4, 8, 4, 8, 4, 8, 4, 8],
    [4, 8, 8, 8, 4, 8, 8, 8],
    [8, 8, 8, 8, 8, 8, 8, 8],
];

/// The same for the rates from 8 on, by the lowest two bits of the rate.
const SLOW: [[u8; 8]; 4] = [
    [0, 1, 0, 1, 0, 1, 0, 1],
    [0, 1, 0, 1, 1, 1, 0, 1],
    [0, 1, 1, 1, 0, 1, 1, 1],
    [0, 1, 1, 1, 1, 1, 1, 1],
];

fn increment(rate: u8, step: usize) -> u16 {
    let steps = match rate {
        0 | 1 => return 0,
        2..=5 => SLOW[0],
        6 | 7 => SLOW[2],
        8..=47 => SLOW[usize::from(rate & 3)],
        _ => FAST[usize::from(rate - 48).min(12)],
    };
    steps[step & 7].into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Attack,
    Decay,
    Fade,
    Release,
}

/// Where an operator is in its envelope.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Envelope {
    phase: Phase,
    attenuation: u16,
    /// How much faster it is for the pitch.
    scaling: u8,
    cycle: u16,
    divider: u8,
}

impl Default for Envelope {
    fn default() -> Envelope {
        Envelope {
            phase: Phase::Release,
            attenuation: SILENT,
            scaling: 0,
            cycle: 1,
            divider: DIVIDER,
        }
    }
}

impl Envelope {
    pub(crate) fn scale(&mut self, operator: &Operator, key_code: u8) {
        self.scaling = key_code >> (3 - operator.scaling.min(3));
    }

    pub(crate) fn strike(&mut self, operator: &Operator) {
        if 2 * operator.attack + self.scaling >= 62 {
            self.phase = Phase::Decay;
            self.attenuation = 0;
        } else {
            self.phase = Phase::Attack;
        }
    }

    pub(crate) fn release(&mut self) {
        self.phase = Phase::Release;
    }

    /// How much quieter than the loudest the operator is now.
    pub(crate) fn attenuation(&self, operator: &Operator) -> u16 {
        (self.attenuation + (u16::from(operator.level) << 3)).min(SILENT)
    }

    /// Whether nothing is left of a note that was let go.
    pub(crate) fn is_over(&self) -> bool {
        self.phase == Phase::Release && self.attenuation == SILENT
    }

    /// Goes on by a sample.
    pub(crate) fn clock(&mut self, operator: &Operator) {
        self.divider -= 1;
        if self.divider > 0 {
            return;
        }
        self.divider = DIVIDER;
        self.cycle += 1;
        self.cycle = (self.cycle & 0xFFF) + (self.cycle >> 12);
        self.turn(operator);
        let rate = self.rate(operator);
        let shift = 11_u8.saturating_sub(rate >> 2);
        if self.cycle & ((1 << shift) - 1) != 0 {
            return;
        }
        let increment = increment(rate, usize::from(self.cycle >> shift));
        self.attenuation = match self.phase {
            Phase::Attack if rate > 61 => self.attenuation,
            // It rises quickly at first.
            Phase::Attack => {
                let step = (!self.attenuation).wrapping_mul(increment) >> 4;
                self.attenuation.wrapping_add(step) & SILENT
            }
            _ => (self.attenuation + increment).min(SILENT),
        };
    }

    /// Goes to the next phase if this one is complete.
    fn turn(&mut self, operator: &Operator) {
        let sustain = match operator.sustain {
            15 => 0x3E0,
            sustain => u16::from(sustain) << 5,
        };
        if self.phase == Phase::Attack && self.attenuation == 0 {
            self.phase = Phase::Decay;
        }
        if self.phase == Phase::Decay && self.attenuation >= sustain {
            self.phase = Phase::Fade;
        }
    }

    fn rate(&self, operator: &Operator) -> u8 {
        let rate = match self.phase {
            Phase::Attack => operator.attack,
            Phase::Decay => operator.decay,
            Phase::Fade => operator.fade,
            Phase::Release => operator.release << 1 | 1,
        };
        match rate {
            0 => 0,
            rate => (2 * rate + self.scaling).min(63),
        }
    }
}
