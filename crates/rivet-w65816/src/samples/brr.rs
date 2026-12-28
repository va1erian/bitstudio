//! Samples in the sound processor's sample format, BRR: blocks of 16 samples of
//! four bits, with a scale and a filter that predicts each from the two before
//! (fullsnes, "SNES APU DSP BRR Samples"; jgenesis snes-core/src/apu/dsp.rs,
//! `apply_brr_shift` and `apply_brr_filter`).

use std::ops::RangeInclusive;

use rivet_record::{Decoder, blocks};

/// The samples of a block.
pub(super) const BLOCK: usize = 16;
/// Its bytes.
pub(super) const BYTES: usize = 9;
/// What stands for the most a channel of the FM chip gives, of 16383: as loud at
/// full volume as a voice on the PC. Several operators together, or notes that
/// swell, may need more.
const FULL: f32 = 6000.0;
/// The most a sample can be. Steps between extremes would wrap around in the
/// interpolation (fullsnes, "SNES APU DSP BRR Pitch").
const MOST: f32 = 15_000.0;

/// The sound processor's own filters.
struct Brr;

impl Decoder for Brr {
    const SCALES: RangeInclusive<u8> = 1..=12;
    const FILTERS: u8 = 4;
    /// Beyond 15 bits the decoder wraps around.
    const MOST: i32 = 0x3FFF;

    fn predict(filter: u8, [older, old]: [i32; 2]) -> i32 {
        match filter {
            0 => 0,
            1 => old + (-old >> 4),
            2 => (old << 1) + (-(3 * old) >> 5) - older + (older >> 4),
            _ => (old << 1) + (-(13 * old) >> 6) - older + ((3 * older) >> 4),
        }
    }
}

/// Whole blocks of samples that repeat from `repeat`, which is where a block
/// begins.
pub(super) fn encode(samples: &[f32], repeat: usize) -> Vec<u8> {
    let wanted: Vec<i32> = samples
        .iter()
        .map(|s| (s * FULL).clamp(-MOST, MOST).round() as i32)
        .collect();
    let blocks = blocks::<Brr>(&wanted, BLOCK, repeat);
    let last = blocks.len().saturating_sub(1);
    let packed = blocks.iter().enumerate().flat_map(|(index, block)| {
        let head = block.scale << 4 | block.filter << 2 | 0x02 | u8::from(index == last);
        let pairs = block.nibbles.as_chunks::<2>().0.iter();
        std::iter::once(head).chain(pairs.map(|[first, second]| first << 4 | second))
    });
    packed.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_record::Block;

    fn decoded(bytes: &[u8]) -> Vec<i32> {
        let blocks: Vec<Block> = bytes
            .chunks(BYTES)
            .map(|block| Block {
                scale: block[0] >> 4,
                filter: block[0] >> 2 & 3,
                nibbles: block[1..].iter().flat_map(|b| [b >> 4, b & 15]).collect(),
            })
            .collect();
        rivet_record::decoded::<Brr>(&blocks)
    }

    #[test]
    fn samples_survive_and_repeat() {
        let wave: Vec<f32> = (0..96)
            .map(|i| (i as f32 / 32.0 * std::f32::consts::TAU).sin())
            .collect();
        let bytes = encode(&wave, 64);
        assert_eq!(bytes.len(), 6 * BYTES);
        let headers = || bytes.chunks(BYTES).map(|block| block[0]);
        assert_eq!(
            headers().map(|h| h & 3).collect::<Vec<_>>(),
            [2, 2, 2, 2, 2, 3]
        );
        let filters: Vec<u8> = headers().map(|h| h >> 2 & 3).collect();
        assert_eq!([filters[0], filters[4]], [0, 0], "{filters:?}");
        for (made, wanted) in decoded(&bytes).iter().zip(&wave) {
            assert!((*made as f32 - wanted * FULL).abs() < FULL / 12.0);
        }
    }

    #[test]
    fn what_is_too_loud_is_cut_off() {
        let samples = [4.0, -4.0].repeat(16);
        let made = decoded(&encode(&samples, 16));
        assert!(
            made.iter().all(|s| (10_000..=0x3FFF).contains(&s.abs())),
            "{made:?}"
        );
    }
}
