//! Cutting sprite frames into hardware sprites.

use rivet_mir::Target;

/// Where one hardware sprite lies in a frame, in tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cut {
    /// Column of the left edge.
    pub x: usize,
    /// Row of the top edge.
    pub y: usize,
    /// Width in tiles.
    pub w: usize,
    /// Height in tiles.
    pub h: usize,
}

impl Cut {
    /// The frame's tiles this cut covers, column by column, as tile offsets
    /// within the frame.
    pub fn column_major(self) -> impl Iterator<Item = (usize, usize)> {
        (self.x..self.x + self.w).flat_map(move |x| (self.y..self.y + self.h).map(move |y| (x, y)))
    }
}

/// The hardware sprites making up a `width` x `height` tile frame.
pub(crate) fn cuts(target: Target, width: usize, height: usize) -> Vec<Cut> {
    match target {
        Target::Pc | Target::MegaDrive => grid(width, height, 4),
        Target::Snes => {
            // 16x16 where both tiles of a pair exist, 8x8 for an odd column
            // and row.
            let (even_w, even_h) = (width & !1, height & !1);
            let mut cuts = grid(even_w, even_h, 2);
            let right = (even_w..width).flat_map(|x| (0..even_h).map(move |y| (x, y)));
            let bottom = (even_h..height).flat_map(|y| (0..width).map(move |x| (x, y)));
            cuts.extend(right.chain(bottom).map(|(x, y)| Cut { x, y, w: 1, h: 1 }));
            cuts
        }
    }
}

fn grid(width: usize, height: usize, step: usize) -> Vec<Cut> {
    (0..height)
        .step_by(step)
        .flat_map(|y| {
            (0..width).step_by(step).map(move |x| Cut {
                x,
                y,
                w: step.min(width - x),
                h: step.min(height - y),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers_once(cuts: &[Cut], width: usize, height: usize) {
        let mut seen = vec![0; width * height];
        for (x, y) in cuts.iter().flat_map(|c| c.column_major()) {
            seen[y * width + x] += 1;
        }
        assert!(seen.iter().all(|&n| n == 1), "{width}x{height}");
    }

    #[test]
    fn every_size_is_covered_exactly_once() {
        for width in 1..=8 {
            for height in 1..=8 {
                for target in Target::ALL {
                    covers_once(&cuts(target, width, height), width, height);
                }
                let fewest = width.div_ceil(4) * height.div_ceil(4);
                assert_eq!(cuts(Target::MegaDrive, width, height).len(), fewest);
                let snes = cuts(Target::Snes, width, height);
                assert!(snes.iter().all(|c| c.w == c.h && c.w <= 2));
            }
        }
    }
}
