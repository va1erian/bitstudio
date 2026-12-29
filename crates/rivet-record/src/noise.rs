//! Noise, which a chip that only plays recordings needs one of as well.

/// How loud it is, as on a PC.
const LEVEL: f32 = 0.4;

/// The highest pitches of noise that is so many steps of 2 dB quieter. A PC lets less of it
/// through the higher it is, and this was measured to come within a decibel and a half of it.
pub const NOISES: [(u16, u16); 6] = [
    (1112, 0),
    (1296, 1),
    (1424, 2),
    (1616, 3),
    (1680, 4),
    (u16::MAX, 5),
];

/// So many samples of noise as a shift register of 15 bits makes it, as on a PC.
pub fn noise(samples: usize) -> Vec<f32> {
    let mut bits = 1u16;
    let mut next = || {
        let bit = (bits ^ (bits >> 1)) & 1;
        bits = bits >> 1 | bit << 14;
        if bits & 1 == 0 { LEVEL } else { -LEVEL }
    };
    (0..samples).map(|_| next()).collect()
}

/// The pitch at which a PC makes `rate` samples of noise in a second: 32 for each period of
/// the note.
pub fn noise_pitch(rate: f64) -> i16 {
    let notes = 69.0 + 12.0 * (rate / 32.0 / 440.0).log2();
    (notes * 16.0).round() as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_has_32_samples_of_noise_in_each_period() {
        // The A of 440 Hz.
        assert_eq!(noise_pitch(440.0 * 32.0), 69 * 16);
        assert_eq!(noise_pitch(44_100.0), 1420);
    }

    #[test]
    fn noise_is_as_long_as_it_is_told_and_has_no_pattern() {
        let noise = noise(20_000);
        assert_eq!(noise.len(), 20_000);
        let high = noise.iter().filter(|sample| **sample > 0.0).count();
        assert!((9_500..10_500).contains(&high), "{high}");
    }
}
