//! Samples in the sound processor's sample format, BRR: blocks of 16 samples of
//! four bits, with a scale and a filter that predicts each from the two before
//! (fullsnes, "SNES APU DSP BRR Samples"; jgenesis snes-core/src/apu/dsp.rs,
//! `apply_brr_shift` and `apply_brr_filter`).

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

/// What the decoder makes of a four-bit value.
fn decode(nibble: i32, shift: u8, filter: u8, [older, old]: [i32; 2]) -> i32 {
    let predicted = match filter {
        0 => 0,
        1 => old + (-old >> 4),
        2 => (old << 1) + (-(3 * old) >> 5) - older + (older >> 4),
        _ => (old << 1) + (-(13 * old) >> 6) - older + ((3 * older) >> 4),
    };
    ((nibble << shift) >> 1) + predicted
}

/// A block with one scale and filter: its bytes, its last two samples and how
/// far it is from `wanted`.
struct Attempt {
    bytes: [u8; BYTES],
    history: [i32; 2],
    error: i64,
}

/// Tries a scale and a filter, and gives up once it is no nearer than `limit`: most are
/// hopeless from the first samples on.
fn attempt(
    wanted: &[i32],
    (shift, filter): (u8, u8),
    mut history: [i32; 2],
    limit: i64,
) -> Option<Attempt> {
    let mut bytes = [0; BYTES];
    bytes[0] = shift << 4 | filter << 2;
    let mut error = 0;
    for (i, &sample) in wanted.iter().enumerate() {
        let distance = |nibble: &i32| {
            let made = decode(*nibble, shift, filter, history);
            // Beyond 15 bits the decoder wraps around.
            let penalty = if made.abs() > 0x3FFF { 1 << 20 } else { 0 };
            (made - sample).abs() + penalty
        };
        // The nearest, or one beside it, as the steps are rounded.
        let middle = ((sample - decode(0, shift, filter, history)) << 1) >> shift;
        let near = (middle - 1).clamp(-8, 7)..=(middle + 2).clamp(-8, 7);
        let nibble = near.min_by_key(distance).unwrap_or(0);
        error += i64::from(distance(&nibble)).pow(2);
        if error >= limit {
            return None;
        }
        history = [history[1], decode(nibble, shift, filter, history)];
        let bits = (nibble & 15) as u8;
        bytes[1 + i / 2] |= if i % 2 == 0 { bits << 4 } else { bits };
    }
    Some(Attempt {
        bytes,
        history,
        error,
    })
}

/// Whole blocks of samples that repeat from `repeat`, which is where a block
/// begins.
pub(super) fn encode(samples: &[f32], repeat: usize) -> Vec<u8> {
    let wanted: Vec<i32> = samples
        .iter()
        .map(|s| (s * FULL).clamp(-MOST, MOST).round() as i32)
        .collect();
    let mut out = Vec::new();
    let mut history = [0; 2];
    for (index, block) in wanted.chunks(BLOCK).enumerate() {
        // Where it begins and where it repeats, a block must not depend on what
        // was played before it.
        let fresh = index == 0 || index * BLOCK == repeat;
        let filters = if fresh { 0..1 } else { 0..4 };
        let attempts = filters.flat_map(|filter| (1..=12).map(move |shift| (shift, filter)));
        let best = attempts.fold(None, |best: Option<Attempt>, form| {
            let limit = best.as_ref().map_or(i64::MAX, |best| best.error);
            attempt(block, form, history, limit).or(best)
        });
        if let Some(mut best) = best {
            let ends = (index + 1) * BLOCK >= wanted.len();
            best.bytes[0] |= 0x02 | u8::from(ends);
            history = best.history;
            out.extend(best.bytes);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(bytes: &[u8]) -> Vec<i32> {
        let mut out = vec![0, 0];
        for block in bytes.chunks(BYTES) {
            for i in 0..BLOCK {
                let byte = block[1 + i / 2];
                let bits = if i % 2 == 0 { byte >> 4 } else { byte & 15 };
                let nibble = i32::from((bits << 4) as i8 >> 4);
                let history = [out[out.len() - 2], out[out.len() - 1]];
                out.push(decode(nibble, block[0] >> 4, block[0] >> 2 & 3, history));
            }
        }
        out.split_off(2)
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
    fn an_attempt_gives_up_only_at_its_limit() {
        let wanted: Vec<i32> = (0..16).map(|i| i * i * 40 - 3000).collect();
        for form in (0..4).flat_map(|filter| (1..=12).map(move |shift| (shift, filter))) {
            let attempt = |limit| attempt(&wanted, form, [200, -700], limit);
            let whole = attempt(i64::MAX).expect("no limit");
            let again = attempt(whole.error + 1).expect("nearer than the limit");
            assert_eq!((again.bytes, again.error), (whole.bytes, whole.error));
            assert!(attempt(whole.error).is_none(), "{form:?}");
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
