//! Samples in the sound chip's format: blocks of 28 samples of four bits, with a scale and
//! a filter that predicts each from the two before (psx-spx, `soundprocessingunitspu.md`,
//! "Sample Data (BRR/SPU-ADPCM)", and `cdromformat.md`, "XA-ADPCM Decompression";
//! starpsx `core/src/spu/voice.rs`, `decode_adpcm_block`).

use std::ops::RangeInclusive;

use rivet_record::{Decoder, blocks};

/// The samples of a block.
pub(super) const BLOCK: usize = 28;
/// Its bytes.
pub(super) const BYTES: usize = 16;
/// What stands for the most a channel of the FM chip gives. Several operators together, or
/// notes that swell, may need more.
const FULL: f32 = 12_000.0;
/// The most a sample can be.
const MOST: f32 = 30_000.0;

/// Bits of a block's second byte: it is the last, it is not silent then but goes on at the
/// one that has the third.
const END: u8 = 1;
const REPEAT: u8 = 2;
const START: u8 = 4;

/// The filters: what they take of the sample before and of the one before that, in 64ths.
const FILTERS: [[i32; 2]; 5] = [[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]];

/// The sound chip's own filters. Its shift is to the right, from 12 bits up: 0 is the
/// largest scale.
struct Adpcm;

impl Decoder for Adpcm {
    const SCALES: RangeInclusive<u8> = 1..=13;
    const FILTERS: u8 = FILTERS.len() as u8;
    const MOST: i32 = 0x7FFF;

    fn predict(filter: u8, [older, old]: [i32; 2]) -> i32 {
        let [of_old, of_older] = FILTERS[usize::from(filter)];
        (old * of_old + older * of_older + 32) / 64
    }
}

/// Whole blocks of samples that repeat from `repeat`, which is where a block begins.
pub(super) fn encode(samples: &[f32], repeat: usize) -> Vec<u8> {
    let wanted: Vec<i32> = samples
        .iter()
        .map(|s| (s * FULL).clamp(-MOST, MOST).round() as i32)
        .collect();
    let blocks = blocks::<Adpcm>(&wanted, BLOCK, repeat);
    let last = blocks.len().saturating_sub(1);
    let packed = blocks.iter().enumerate().flat_map(|(index, block)| {
        let head = block.filter << 4 | (13 - block.scale);
        let start = if index * BLOCK == repeat { START } else { 0 };
        let end = if index == last { END | REPEAT } else { 0 };
        let pairs = block.nibbles.as_chunks::<2>().0.iter();
        let pairs = pairs.map(|[first, second]| first | second << 4);
        [head, start | end].into_iter().chain(pairs)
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
                scale: 13 - (block[0] & 15),
                filter: block[0] >> 4,
                nibbles: block[2..].iter().flat_map(|b| [b & 15, b >> 4]).collect(),
            })
            .collect();
        rivet_record::decoded::<Adpcm>(&blocks)
    }

    #[test]
    fn samples_survive_and_repeat() {
        let wave: Vec<f32> = (0..6 * BLOCK)
            .map(|i| (i as f32 / 28.0 * std::f32::consts::TAU).sin())
            .collect();
        let bytes = encode(&wave, 4 * BLOCK);
        assert_eq!(bytes.len(), 6 * BYTES);
        let flags: Vec<u8> = bytes.chunks(BYTES).map(|block| block[1]).collect();
        assert_eq!(flags, [0, 0, 0, 0, START, END | REPEAT]);
        // Neither depends on what was before.
        assert_eq!([bytes[0] >> 4, bytes[4 * BYTES] >> 4], [0, 0]);
        for (made, wanted) in decoded(&bytes).iter().zip(&wave) {
            assert!((*made as f32 - wanted * FULL).abs() < FULL / 12.0);
        }
    }

    #[test]
    fn one_block_begins_and_ends_what_repeats() {
        assert_eq!(encode(&[0.0; BLOCK], 0)[1], START | END | REPEAT);
    }

    #[test]
    fn what_is_too_loud_is_cut_off() {
        let samples = [4.0, -4.0].repeat(BLOCK);
        let made = decoded(&encode(&samples, BLOCK));
        assert!(
            made.iter().all(|s| (20_000..=0x7FFF).contains(&s.abs())),
            "{made:?}"
        );
    }
}
