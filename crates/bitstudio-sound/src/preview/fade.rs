//! Going from one sound to another within a frame, which is not heard as a
//! click.

/// Goes from `from` to `volume` times `to` over the length of a frame. The
/// machines' frames differ by a few samples; one that is silent has none.
pub(super) fn faded(from: &[[f32; 2]], to: &[[f32; 2]], volume: f32) -> Vec<[f32; 2]> {
    let count = if to.is_empty() { from.len() } else { to.len() };
    let at = |sound: &[[f32; 2]], i: usize| sound.get(i).copied().unwrap_or_default();
    let mixed = |i: usize| {
        let part = (i + 1) as f32 / count as f32;
        let (a, b) = (at(from, i), at(to, i));
        [0, 1].map(|side| a[side] * (1.0 - part) + b[side] * part * volume)
    };
    (0..count).map(mixed).collect()
}

/// How loud `sound` is, leaving out any constant part.
pub(super) fn level(sound: &[[f32; 2]]) -> f32 {
    if sound.is_empty() {
        return 0.0;
    }
    let count = sound.len() as f32;
    let mono = || sound.iter().map(|[left, right]| (left + right) / 2.0);
    let mean = mono().sum::<f32>() / count;
    (mono().map(|s| (s - mean) * (s - mean)).sum::<f32>() / count).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_machines_is_gradual() {
        let (loud, other) = ([[1.0; 2]; 4], [[-1.0; 2]; 5]);
        assert_eq!(faded(&loud, &loud, 1.0), loud);
        let mixed = faded(&loud, &other, 1.0);
        assert_eq!(mixed.len(), 5);
        assert!(mixed[0][0] > 0.5 && mixed[4][0] == -1.0);
        assert_eq!(faded(&loud, &[], 1.0)[3], [0.0; 2]);
        assert_eq!(faded(&loud, &loud, 0.0)[3], [0.0; 2]);
    }

    #[test]
    fn a_constant_is_not_loud() {
        assert_eq!(level(&[]), 0.0);
        assert_eq!(level(&[[0.5; 2]; 8]), 0.0);
        assert_eq!(level(&[[1.0; 2], [0.0; 2]]), 0.5);
    }
}
