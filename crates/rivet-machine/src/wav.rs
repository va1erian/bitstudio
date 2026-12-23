//! Sound as WAV files.

use crate::SAMPLE_RATE;

/// Bytes of one stereo 16-bit sample pair.
const FRAME: u32 = 4;

/// Encodes stereo samples at [`SAMPLE_RATE`] as a 16-bit PCM WAV file.
///
/// Samples outside -1..=1 are clipped. A WAV file cannot exceed 4 GiB; what
/// does not fit is left out.
pub fn wav_bytes(samples: &[[f32; 2]]) -> Vec<u8> {
    let most = ((u32::MAX - 36) / FRAME) as usize;
    let samples = &samples[..samples.len().min(most)];
    let data_len = samples.len() as u32 * FRAME;
    let mut file = Vec::with_capacity(44 + data_len as usize);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data_len).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes()); // format chunk size
    file.extend_from_slice(&1u16.to_le_bytes()); // PCM
    file.extend_from_slice(&2u16.to_le_bytes()); // channels
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&(SAMPLE_RATE * FRAME).to_le_bytes());
    file.extend_from_slice(&(FRAME as u16).to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    file.extend_from_slice(b"data");
    file.extend_from_slice(&data_len.to_le_bytes());
    for &sample in samples.iter().flatten() {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        file.extend_from_slice(&value.to_le_bytes());
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_samples() {
        let file = wav_bytes(&[[1.0, -2.0], [0.0, 0.5]]);
        assert_eq!(file.len(), 52);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(file[4..8], 44u32.to_le_bytes());
        assert_eq!(file[22..24], 2u16.to_le_bytes());
        assert_eq!(file[24..28], 48_000u32.to_le_bytes());
        assert_eq!(file[40..44], 8u32.to_le_bytes());
        assert_eq!(file[44..46], i16::MAX.to_le_bytes());
        assert_eq!(file[46..48], (-i16::MAX).to_le_bytes());
        assert_eq!(file[50..52], 16_384i16.to_le_bytes());
    }
}
