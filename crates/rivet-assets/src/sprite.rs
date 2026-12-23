//! Cutting sprite frames into hardware sprites and placing their tiles.

use rivet_mir::Target;

/// Tiles in a row of the Super Nintendo's sprite tile area.
const SNES_ROW: usize = 16;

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

/// Hands out places in the 16 tiles wide Super Nintendo sprite tile area.
///
/// All 16x16 blocks have to be taken before the first single tile, which then
/// fills what the blocks left free.
#[derive(Default)]
pub(crate) struct ObjArea {
    used: Vec<bool>,
    blocks: usize,
    next_single: usize,
}

impl ObjArea {
    /// Takes a 2x2 block and returns its top left tile.
    pub fn block(&mut self) -> usize {
        let per_row = SNES_ROW / 2;
        let base = self.blocks / per_row * 2 * SNES_ROW + self.blocks % per_row * 2;
        self.blocks += 1;
        for tile in [base, base + 1, base + SNES_ROW, base + SNES_ROW + 1] {
            self.take(tile);
        }
        base
    }

    /// Takes the first free tile.
    pub fn single(&mut self) -> usize {
        while self.used.get(self.next_single) == Some(&true) {
            self.next_single += 1;
        }
        self.take(self.next_single);
        self.next_single
    }

    /// One past the highest tile taken.
    pub fn len(&self) -> usize {
        self.used.len()
    }

    fn take(&mut self, tile: usize) {
        if tile >= self.used.len() {
            self.used.resize(tile + 1, false);
        }
        self.used[tile] = true;
    }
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

    #[test]
    fn singles_fill_the_holes_blocks_leave() {
        let mut area = ObjArea::default();
        assert_eq!([area.block(), area.block()], [0, 2]);
        assert_eq!(area.len(), 20);
        let singles: Vec<usize> = (0..13).map(|_| area.single()).collect();
        assert_eq!(singles[..12], (4..16).collect::<Vec<_>>());
        assert_eq!(singles[12], 20);
    }

    #[test]
    fn the_ninth_block_starts_the_third_row() {
        let mut area = ObjArea::default();
        let last = (0..9).map(|_| area.block()).last();
        assert_eq!(last, Some(32));
        assert_eq!(area.len(), 50);
    }
}
