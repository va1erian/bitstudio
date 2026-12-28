//! What the tests ask of a recording.

/// Louder than what the machines make of silence.
const HEARD: f32 = 0.004;

/// The samples in a millisecond.
const MILLISECOND: usize = rivet_machine::SAMPLE_RATE as usize / 1000;

/// Where the sound changes by more than a trace within a millisecond. The level
/// alone does not tell: switched on, a Mega Drive takes a while to settle.
pub fn first_sound(samples: &[[f32; 2]]) -> Option<usize> {
    let changes = |slice: &[[f32; 2]]| (slice[MILLISECOND][0] - slice[0][0]).abs() > HEARD;
    samples.windows(MILLISECOND + 1).position(changes)
}

/// The frequency that `samples` repeat with, from how often they do.
pub fn frequency(samples: &[[f32; 2]], expected: f64) -> f64 {
    let rate = f64::from(rivet_machine::SAMPLE_RATE);
    let mean = samples.iter().map(|s| s[0]).sum::<f32>() / samples.len() as f32;
    let lags = (rate / expected * 0.9) as usize..(rate / expected * 1.1) as usize + 2;
    let alike = |lag: &usize| -> f32 {
        let pairs = samples.iter().zip(&samples[*lag..]).take(4000);
        pairs.map(|(a, b)| (a[0] - mean) * (b[0] - mean)).sum()
    };
    let best = lags.max_by(|a, b| alike(a).total_cmp(&alike(b)));
    rate / best.expect("a lag") as f64
}
