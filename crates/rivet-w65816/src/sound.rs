//! Tables the sound runtime reads, generated at build time.

use rivet_mir::instruments::WaveInstrument;

use crate::spc::LENGTHS;

/// Voice volume per level, about 2 dB apart, as a DSP `VOL` value.
pub(crate) const VOLUMES: [u16; 16] = [0, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 64, 80];

/// DSP pitch for each sixteenth of a semitone, with the sample that plays it in
/// the top two bits. A loop of `n` samples played at pitch `p` sounds at
/// `p * 32000 / 4096 / n` Hz. A wave is there with 64, 32, 16 and 8 samples
/// ([`LENGTHS`]), and a note takes the longest of which the DSP need not skip
/// any: what it skips comes back as false tones.
pub(crate) fn pitches() -> Vec<u16> {
    (0..2048)
        .map(|i| {
            let semitones = f64::from(i) / 16.0 - 69.0;
            let frequency = 440.0 * (semitones / 12.0).exp2();
            let pitch = |n: usize| (frequency * n as f64 * 4096.0 / 32_000.0).round() as u16;
            let last = LENGTHS.len() - 1;
            let fits = LENGTHS.iter().position(|&n| pitch(n) <= 0x1000);
            let size = fits.unwrap_or(last);
            pitch(LENGTHS[size]).max(1) | (size as u16) << 14
        })
        .collect()
}

/// The records of the instruments, as `runtime/sound.s` describes them.
pub(crate) fn instruments(instruments: &[WaveInstrument]) -> Vec<u16> {
    let mut wave = 0;
    let mut words = Vec::new();
    for instrument in instruments {
        let e = &instrument.envelope;
        let adsr1 = 0x80 | e.decay << 4 | e.attack;
        let adsr2 = e.sustain << 5 | e.fade;
        // GAIN: fall exponentially.
        let gain = 0xA0 | u16::from(e.release);
        words.extend([u16::from_le_bytes([adsr1, adsr2]), gain]);
        // Noise plays over any sample; without a sweep, it stays at that one.
        let Some(table) = instrument.table() else {
            words.extend([0, 0, 0, 255, 0, 1]);
            continue;
        };
        let samples = LENGTHS.len() as u16;
        let last = (table.waves.len() - 1) as u16;
        words.extend([
            wave * samples,
            last * samples,
            u16::from(table.repeat_from) * samples,
            u16::from(table.sweep),
            table.octaves_below() as u16 * 12 * 16,
            0,
        ]);
        wave += last + 1;
    }
    words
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
        // Silent: ADSR off, and a gain of 0.
        writes.extend([(5, 0), (7, 0), (4, 0), (2, 0), (3, 0)].map(|(r, v)| word(base + r, v)));
    }
    writes.push(word(0x5C, 0));
    writes
}
