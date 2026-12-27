//! The outline of a recording: how low and how high it goes under each column of
//! its picture.

/// The least and the greatest sample of each of `columns` equal parts. A part
/// narrower than a sample shows the sample it is in.
pub(super) fn peaks(samples: &[i16], columns: usize) -> Vec<(i16, i16)> {
    if samples.is_empty() {
        return Vec::new();
    }
    // Widened: a long recording times a wide picture passes 32 bits.
    let edge = |at: usize| (at as u64 * samples.len() as u64 / columns as u64) as usize;
    (0..columns)
        .map(|column| {
            let from = edge(column).min(samples.len() - 1);
            let part = &samples[from..edge(column + 1).max(from + 1)];
            let low = part.iter().copied().min().unwrap_or_default();
            let high = part.iter().copied().max().unwrap_or_default();
            (low, high)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_is_under_some_column() {
        let samples = [1, -5, 3, 7, -2, 0, 9, 4];
        assert_eq!(peaks(&samples, 2), [(-5, 7), (-2, 9)]);
        assert_eq!(peaks(&samples, 3), [(-5, 1), (-2, 7), (0, 9)]);
    }

    #[test]
    fn more_columns_than_samples_repeat_them() {
        assert_eq!(peaks(&[5, 6], 4), [(5, 5), (5, 5), (6, 6), (6, 6)]);
    }

    #[test]
    fn nothing_has_no_outline() {
        assert!(peaks(&[], 10).is_empty());
        assert!(peaks(&[1], 0).is_empty());
    }
}
