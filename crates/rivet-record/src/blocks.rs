//! Samples of four bits in blocks, each block with a scale and a filter that predicts a
//! sample from the two before it. The chips that play recordings differ in the filters and in
//! how they pack the bits.

use std::ops::RangeInclusive;

/// How a chip makes a sample from four bits.
pub trait Decoder {
    /// By how much the four bits can be scaled: `n << scale >> 1`.
    const SCALES: RangeInclusive<u8>;
    /// How many filters there are. The first predicts nothing.
    const FILTERS: u8;
    /// The most that a sample may be, as what is beyond does not come out right.
    const MOST: i32;

    /// What `filter` expects after two samples, the older first.
    fn predict(filter: u8, history: [i32; 2]) -> i32;
}

/// A block of samples in four bits each.
#[derive(Clone, Debug)]
pub struct Block {
    /// One of [`Decoder::SCALES`].
    pub scale: u8,
    /// Below [`Decoder::FILTERS`].
    pub filter: u8,
    /// Each in the lower half of a byte, with its sign there.
    pub nibbles: Vec<u8>,
}

/// A block, its last two samples and how far it is from what was wanted.
struct Attempt {
    block: Block,
    history: [i32; 2],
    error: i64,
}

fn decode<D: Decoder>(nibble: i32, scale: u8, filter: u8, history: [i32; 2]) -> i32 {
    ((nibble << scale) >> 1) + D::predict(filter, history)
}

/// Tries a scale and a filter, and gives up once it is no nearer than `limit`: most are
/// hopeless from the first samples on.
fn attempt<D: Decoder>(
    wanted: &[i32],
    (scale, filter): (u8, u8),
    mut history: [i32; 2],
    limit: i64,
) -> Option<Attempt> {
    let mut nibbles = Vec::with_capacity(wanted.len());
    let mut error = 0;
    for &sample in wanted {
        let distance = |nibble: &i32| {
            let made = decode::<D>(*nibble, scale, filter, history);
            let penalty = if made.abs() > D::MOST { 1 << 20 } else { 0 };
            (made - sample).abs() + penalty
        };
        // The nearest, or one beside it, as the steps are rounded.
        let middle = ((sample - decode::<D>(0, scale, filter, history)) << 1) >> scale;
        let near = (middle - 1).clamp(-8, 7)..=(middle + 2).clamp(-8, 7);
        let nibble = near.min_by_key(distance).unwrap_or(0);
        error += i64::from(distance(&nibble)).pow(2);
        if error >= limit {
            return None;
        }
        history = [history[1], decode::<D>(nibble, scale, filter, history)];
        nibbles.push((nibble & 15) as u8);
    }
    let block = Block {
        scale,
        filter,
        nibbles,
    };
    Some(Attempt {
        block,
        history,
        error,
    })
}

/// The blocks of `size` that come nearest to `wanted`. The first and the one that begins at
/// `repeat` do not depend on what was played before them.
pub fn blocks<D: Decoder>(wanted: &[i32], size: usize, repeat: usize) -> Vec<Block> {
    let mut history = [0; 2];
    let encode = |(index, part): (usize, &[i32])| {
        let fresh = index == 0 || index * size == repeat;
        let filters = 0..if fresh { 1 } else { D::FILTERS };
        let forms = filters.flat_map(|filter| D::SCALES.map(move |scale| (scale, filter)));
        let best = forms.fold(None, |best: Option<Attempt>, form| {
            let limit = best.as_ref().map_or(i64::MAX, |best| best.error);
            attempt::<D>(part, form, history, limit).or(best)
        })?;
        history = best.history;
        Some(best.block)
    };
    wanted.chunks(size).enumerate().filter_map(encode).collect()
}

/// What a chip makes of blocks, to look at them.
pub fn decoded<D: Decoder>(blocks: &[Block]) -> Vec<i32> {
    let mut history = [0; 2];
    let mut made = Vec::new();
    for block in blocks {
        for nibble in &block.nibbles {
            let nibble = i32::from((nibble << 4) as i8 >> 4);
            let sample = decode::<D>(nibble, block.scale, block.filter, history);
            history = [history[1], sample];
            made.push(sample);
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expects a straight line, or half of the last sample.
    struct Lines;

    impl Decoder for Lines {
        const SCALES: RangeInclusive<u8> = 1..=12;
        const FILTERS: u8 = 3;
        const MOST: i32 = 0x3FFF;

        fn predict(filter: u8, [older, old]: [i32; 2]) -> i32 {
            [0, old >> 1, 2 * old - older][usize::from(filter)]
        }
    }

    #[test]
    fn an_attempt_gives_up_only_at_its_limit() {
        let wanted: Vec<i32> = (0..16).map(|i| i * i * 40 - 3000).collect();
        for form in (0..3).flat_map(|filter| (1..=12).map(move |scale| (scale, filter))) {
            let attempt = |limit| attempt::<Lines>(&wanted, form, [200, -700], limit);
            let whole = attempt(i64::MAX).expect("no limit");
            let again = attempt(whole.error + 1).expect("nearer than the limit");
            assert_eq!(again.error, whole.error);
            assert_eq!(again.block.nibbles, whole.block.nibbles);
            assert!(attempt(whole.error).is_none(), "{form:?}");
        }
    }

    #[test]
    fn blocks_come_near_and_two_of_them_begin_anew() {
        let wave = |i: i32| (f64::from(i) * 0.2).sin() * 6000.0;
        let wanted: Vec<i32> = (0..96).map(|i| wave(i) as i32).collect();
        let blocks = blocks::<Lines>(&wanted, 16, 64);
        assert_eq!([blocks[0].filter, blocks[4].filter], [0, 0]);
        assert!(blocks[1].filter > 0);
        for (made, wanted) in decoded::<Lines>(&blocks).iter().zip(&wanted) {
            assert!((made - wanted).abs() < 600, "{made} for {wanted}");
        }
    }
}
