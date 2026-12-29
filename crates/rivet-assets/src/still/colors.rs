//! Colours, how far they are from each other, and the few that stand for many.

use std::collections::BTreeMap;

/// Red, green and blue from 0 to 255, signed as what is computed with them may be below 0.
pub(super) type Rgb = [i32; 3];

/// How much a difference in red, green and blue counts, roughly as the eye has it.
const WEIGHTS: [i32; 3] = [2, 4, 3];

/// How far two colours are apart, squared.
pub(super) fn distance(a: Rgb, b: Rgb) -> i64 {
    let part = |i: usize| WEIGHTS[i] * (a[i] - b[i]) * (a[i] - b[i]);
    i64::from(part(0) + part(1) + part(2))
}

/// A colour that a pixel can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Choice {
    pub color: Rgb,
    /// What stands for it in the machine's memory.
    pub code: u8,
}

/// The first of `choices`, of which there is at least one, that is nearest to `color`, and
/// how far it is.
pub(super) fn nearest(choices: &[Choice], color: Rgb) -> (i64, Choice) {
    let mut best = (i64::MAX, choices[0]);
    for &choice in choices {
        let far = distance(choice.color, color);
        if far < best.0 {
            best = (far, choice);
        }
    }
    best
}

/// Colours and how many pixels have each.
type Counted = Vec<(Rgb, i64)>;

/// How often the means move to the middle of the colours that are nearest to them.
const ROUNDS: usize = 8;

/// At most `most` colours that stand for all `pixels`: the median cut, where the part that
/// differs most is the next to be cut in two, and then k-means.
pub(super) fn few_for_many(pixels: impl Iterator<Item = Rgb>, most: usize) -> Vec<Rgb> {
    let mut counts = BTreeMap::new();
    for pixel in pixels {
        // No machine shows finer steps, and there are far fewer of these.
        *counts.entry(pixel.map(|part| part & !3)).or_insert(0) += 1;
    }
    let all: Counted = counts.into_iter().collect();
    if all.is_empty() || most == 0 {
        return Vec::new();
    }
    let mut parts = vec![(widest(&all), all.clone())];
    while parts.len() < most {
        let differing = parts.iter().enumerate().max_by_key(|(_, (cut, _))| cut.by);
        let Some(at) = differing.filter(|(_, (cut, _))| cut.by > 0).map(|(i, _)| i) else {
            break;
        };
        let (cut, part) = parts.swap_remove(at);
        let halves: (Counted, Counted) = part
            .into_iter()
            .partition(|(color, _)| color[cut.axis] <= cut.at);
        parts.extend([halves.0, halves.1].map(|half| (widest(&half), half)));
    }
    let mut means: Vec<Rgb> = parts.iter().map(|(_, part)| mean(part)).collect();
    for _ in 0..ROUNDS {
        settle(&mut means, &all);
    }
    means
}

/// Where a part is cut in two.
struct Cut {
    /// How much its colours differ there, weighed by how many pixels have them.
    by: i64,
    /// Whether that is in red, green or blue.
    axis: usize,
    /// The last value of the lower half.
    at: i32,
}

fn sums(part: &Counted, axis: usize) -> (i64, i64) {
    part.iter().fold((0, 0), |(count, sum), (color, n)| {
        (count + n, sum + n * i64::from(color[axis]))
    })
}

fn widest(part: &Counted) -> Cut {
    let along = |axis: usize| {
        let (count, sum) = sums(part, axis);
        let squares = part
            .iter()
            .map(|(color, n)| n * i64::from(color[axis]).pow(2));
        let count = count.max(1);
        Cut {
            by: i64::from(WEIGHTS[axis]) * (squares.sum::<i64>() - sum * sum / count),
            axis,
            at: (sum / count) as i32,
        }
    };
    // Rounded down, a part of one value could seem to differ from its mean.
    let same = |axis: usize| part.iter().all(|(color, _)| color[axis] == part[0].0[axis]);
    let cuts = (0..3).map(|axis| {
        if same(axis) {
            Cut { by: 0, axis, at: 0 }
        } else {
            along(axis)
        }
    });
    cuts.max_by_key(|cut| cut.by).expect("there are three")
}

fn mean(part: &Counted) -> Rgb {
    std::array::from_fn(|axis| {
        let (count, sum) = sums(part, axis);
        (sum / count.max(1)) as i32
    })
}

/// Moves each of the `means` to the middle of the colours that are nearest to it.
fn settle(means: &mut [Rgb], all: &Counted) {
    let mut near: Vec<Counted> = vec![Vec::new(); means.len()];
    for &(color, count) in all {
        let closest = (0..means.len()).min_by_key(|&i| distance(means[i], color));
        near[closest.unwrap_or(0)].push((color, count));
    }
    for (old, part) in means.iter_mut().zip(&near) {
        if !part.is_empty() {
            *old = mean(part);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn few_colours_are_all_kept() {
        let colors = [[0, 0, 0], [252, 0, 0], [0, 128, 64]];
        let pixels = colors.iter().cycle().take(90).copied();
        let mut found = few_for_many(pixels, 8);
        found.sort_unstable();
        assert_eq!(found, [[0, 0, 0], [0, 128, 64], [252, 0, 0]]);
        assert_eq!(few_for_many([[4, 4, 4]].into_iter(), 1), [[4, 4, 4]]);
        assert!(few_for_many(std::iter::empty(), 8).is_empty());
        assert!(few_for_many(colors.into_iter(), 0).is_empty());
    }

    #[test]
    fn many_colours_get_one_that_is_near() {
        let ramp = || (0..256).map(|v| [v, v, v]);
        let found = few_for_many(ramp(), 16);
        assert_eq!(found.len(), 16);
        let far = |color| found.iter().map(|&f| distance(f, color)).min();
        // 9 is the sum of the weights, and 10 half a step and what is rounded.
        assert!(ramp().all(|color| far(color) <= Some(9 * 10 * 10)));
    }
}
