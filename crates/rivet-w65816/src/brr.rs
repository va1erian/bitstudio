//! Waves in the sound processor's sample format, BRR: blocks of 16 samples of
//! four bits, with a scale and a filter that predicts each from the two before
//! (fullsnes, "SNES APU DSP BRR Samples"; jgenesis snes-core/src/apu/dsp.rs,
//! `apply_brr_shift` and `apply_brr_filter`).

const BLOCK: usize = 16;
/// The peak of a wave, of 16383: as loud at full volume as a voice on the PC.
const PEAK: f32 = 6000.0;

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
    bytes: [u8; 9],
    history: [i32; 2],
    error: i64,
}

fn attempt(wanted: &[i32], shift: u8, filter: u8, mut history: [i32; 2]) -> Attempt {
    let mut bytes = [0; 9];
    bytes[0] = shift << 4 | filter << 2;
    let mut error = 0;
    for (i, &sample) in wanted.iter().enumerate() {
        let distance = |nibble: &i32| {
            let made = decode(*nibble, shift, filter, history);
            // Beyond 15 bits the decoder wraps around.
            let penalty = if made.abs() > 0x3FFF { 1 << 20 } else { 0 };
            (made - sample).abs() + penalty
        };
        let nibble = (-8..8).min_by_key(distance).unwrap_or(0);
        error += i64::from(distance(&nibble)).pow(2);
        history = [history[1], decode(nibble, shift, filter, history)];
        let bits = (nibble & 15) as u8;
        bytes[1 + i / 2] |= if i % 2 == 0 { bits << 4 } else { bits };
    }
    Attempt {
        bytes,
        history,
        error,
    }
}

/// One period of a wave, from -1 to 1, as a sample that repeats for ever. One
/// shorter than a block is in it several times.
pub(crate) fn encode(wave: &[f32]) -> Vec<u8> {
    let length = wave.len().max(BLOCK);
    let repeated = wave.iter().cycle().take(length);
    let wanted: Vec<i32> = repeated.map(|s| (s * PEAK).round() as i32).collect();
    let blocks = length / BLOCK;
    let mut out = Vec::new();
    let mut history = [0; 2];
    for (index, block) in wanted.chunks(BLOCK).enumerate() {
        // The first block must not depend on what was played before it.
        let filters = if index == 0 { 0..1 } else { 0..4 };
        let attempts = filters.flat_map(|filter| (1..=12).map(move |shift| (shift, filter)));
        let best = attempts
            .map(|(shift, filter)| attempt(block, shift, filter, history))
            .min_by_key(|attempt| attempt.error);
        if let Some(mut best) = best {
            best.bytes[0] |= 0x02 | u8::from(index + 1 == blocks);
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
        for block in bytes.chunks(9) {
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
    fn a_wave_survives_and_loops() {
        let wave: Vec<f32> = (0..64)
            .map(|i| (i as f32 / 64.0 * std::f32::consts::TAU).sin())
            .collect();
        let bytes = encode(&wave);
        assert_eq!(bytes.len(), 36);
        let flags: Vec<u8> = bytes.chunks(9).map(|block| block[0] & 3).collect();
        assert_eq!(flags, [2, 2, 2, 3]);
        assert_eq!(bytes[0] >> 2 & 3, 0, "the loop starts without a filter");
        for (made, wanted) in decoded(&bytes).iter().zip(&wave) {
            assert!((*made as f32 - wanted * PEAK).abs() < PEAK / 12.0);
        }
    }

    #[test]
    fn a_short_wave_fills_a_block() {
        let bytes = encode(&[0.0, 0.7, 1.0, 0.7, 0.0, -0.7, -1.0, -0.7]);
        assert_eq!(bytes.len(), 9);
        assert_eq!(bytes[1..5], bytes[5..9]);
    }
}
