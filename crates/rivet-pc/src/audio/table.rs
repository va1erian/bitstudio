//! The waves of an instrument, and the way of a note through them.

use rivet_mir::instruments::{MAX_HARMONICS, Wavetable};

use super::FRAME_SAMPLES;

/// The samples of a wave: enough to draw straight lines between them.
const LENGTH: usize = 2048;
/// Harmonics are kept below this part of the sample rate, 20 kHz.
const HIGHEST: f64 = 20_000.0 / 48_000.0;
/// The harmonics of each copy of a wave. They are close enough together that a
/// note is never much duller than the one below it.
const SIZES: [usize; 12] = [MAX_HARMONICS, 45, 32, 23, 16, 11, 8, 6, 4, 3, 2, 1];

/// The waves of one instrument, by size and then in their order.
pub(super) struct Bank {
    sizes: [Vec<Vec<f32>>; SIZES.len()],
    /// Periods of the note in each wave.
    cycles: f64,
    /// The samples each wave lasts.
    sweep: u32,
    repeat_from: usize,
}

/// Where a note is in its waves.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Place {
    wave: usize,
    /// The samples since the wave before.
    age: u32,
    /// The position in the wave, 0..1.
    phase: f64,
}

impl Bank {
    pub(super) fn new(table: &Wavetable) -> Bank {
        Bank {
            sizes: SIZES.map(|harmonics| table.render(LENGTH, harmonics)),
            cycles: f64::from(table.cycles),
            sweep: u32::from(table.sweep) * FRAME_SAMPLES as u32,
            repeat_from: usize::from(table.repeat_from),
        }
    }

    /// The next sample of a note with `step` cycles per sample.
    pub(super) fn sample(&self, place: &mut Place, step: f64) -> f32 {
        let step = step / self.cycles;
        let room = HIGHEST / step.max(f64::MIN_POSITIVE);
        let fits = |harmonics: &usize| *harmonics as f64 <= room;
        let size = SIZES.iter().position(fits).unwrap_or(SIZES.len() - 1);
        let waves = &self.sizes[size];
        let next = self.after(place.wave);
        let part = place.age as f32 / self.sweep as f32;
        let from = read(&waves[place.wave], place.phase);
        let to = read(&waves[next], place.phase);
        place.phase = (place.phase + step).fract();
        place.age += 1;
        if place.age >= self.sweep {
            place.age = 0;
            place.wave = next;
        }
        from + (to - from) * part
    }

    fn after(&self, wave: usize) -> usize {
        if wave + 1 < self.sizes[0].len() {
            wave + 1
        } else {
            self.repeat_from
        }
    }
}

fn read(wave: &[f32], phase: f64) -> f32 {
    let at = phase * wave.len() as f64;
    let index = at as usize % wave.len();
    let (a, b) = (wave[index], wave[(index + 1) % wave.len()]);
    a + (b - a) * (at.fract() as f32)
}
