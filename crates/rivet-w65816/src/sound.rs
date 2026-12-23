//! Tables the sound runtime reads, generated at build time.

/// Voice volume per level, about 2 dB apart, as a DSP `VOL` value.
pub(crate) const VOLUMES: [u16; 16] = [0, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 64, 80];

/// Marks a pitch that plays the short samples.
const SHORT: u16 = 0x8000;

/// DSP pitch for each sixteenth of a semitone. A loop of `n` samples played at
/// pitch `p` sounds at `p * 32000 / 4096 / n` Hz: `p = 4.096 * frequency` for
/// the 32-sample waves. The pitch register ends at `$3FFF`, 4 kHz, so higher
/// notes play waves of 8 samples and have the top bit set.
pub(crate) fn pitches() -> Vec<u16> {
    (0..2048)
        .map(|i| {
            let semitones = f64::from(i) / 16.0 - 69.0;
            let frequency = 440.0 * (semitones / 12.0).exp2();
            let long = (frequency * 4.096).round();
            if long <= f64::from(0x3FFF) {
                long.max(1.0) as u16
            } else {
                SHORT | (frequency * 1.024).round() as u16
            }
        })
        .collect()
}

/// The DSP writes made once at boot, as `value << 8 | register`.
pub(crate) fn dsp_init() -> Vec<u16> {
    let word = |register: u8, value: u8| u16::from(value) << 8 | u16::from(register);
    let mut writes = vec![
        word(0x6C, 0x20), // FLG: unmuted, echo writes off
        word(0x5C, 0xFF), // KOF all
        word(0x2D, 0),    // PMON
        word(0x3D, 0),    // NON
        word(0x4D, 0),    // EON
        word(0x5D, 0x03), // DIR: the directory at $0300
        word(0x0C, 0x60), // main volume left and right
        word(0x1C, 0x60),
        word(0x2C, 0), // echo volume
        word(0x3C, 0),
    ];
    for voice in 0..6 {
        let base = voice << 4;
        // ADSR off and direct gain: a steady tone.
        writes.extend([(5, 0), (7, 0x7F), (4, 0), (2, 0), (3, 0)].map(|(r, v)| word(base + r, v)));
    }
    writes.push(word(0x5C, 0));
    writes
}
