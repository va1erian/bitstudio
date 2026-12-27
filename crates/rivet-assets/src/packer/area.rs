//! Handing out the tiles of a video memory.

use crate::stage_set::Stages;

/// Tiles in a row of the Super Nintendo's sprite tile area.
const SNES_ROW: usize = 16;

/// A video memory: which stages use each tile. Stages can use
/// the same tile for different things.
#[derive(Default)]
pub(super) struct Area {
    used: Vec<Stages>,
    /// Everything below is used by all stages that take tiles.
    full: usize,
    /// All stages that took a tile so far.
    stages: Stages,
}

impl Area {
    /// An area whose tile 0 is taken in every stage: the blank tile.
    pub fn with_blank() -> Area {
        Area {
            used: vec![Stages::EVERY],
            ..Area::default()
        }
    }

    /// Takes the first `len` tiles in a row that are free in `stages`, and
    /// returns the first of them.
    pub fn run(&mut self, len: usize, stages: Stages) -> usize {
        self.stages |= stages;
        // No stage yet would be "within" any tile, also a free one.
        while !self.stages.is_empty()
            && self
                .used
                .get(self.full)
                .is_some_and(|&used| self.stages.within(used))
        {
            self.full += 1;
        }
        let mut at = self.full;
        while let Some(taken) = (at..at + len)
            .rev()
            .find(|&tile| !self.is_free(tile, stages))
        {
            at = taken + 1;
        }
        (at..at + len).for_each(|tile| self.take(tile, stages));
        at
    }

    /// Takes the first 2x2 block of the 16 tiles wide Super Nintendo sprite
    /// area that is free in `stages`, and returns its top left tile. A block
    /// begins at an even column and row.
    pub fn block(&mut self, stages: Stages) -> usize {
        self.stages |= stages;
        let per_row = SNES_ROW / 2;
        let mut n = self.full / (2 * SNES_ROW) * per_row;
        loop {
            let base = n / per_row * 2 * SNES_ROW + n % per_row * 2;
            let block = [base, base + 1, base + SNES_ROW, base + SNES_ROW + 1];
            if block.iter().all(|&tile| self.is_free(tile, stages)) {
                block.iter().for_each(|&tile| self.take(tile, stages));
                return base;
            }
            n += 1;
        }
    }

    /// Keeps `tiles` from being taken in any stage.
    pub fn reserve(&mut self, tiles: std::ops::Range<usize>) {
        tiles.for_each(|tile| self.take(tile, Stages::EVERY));
    }

    /// One past the highest tile a stage uses.
    pub fn end(&self, stage: usize) -> usize {
        let last = self.used.iter().rposition(|used| used.contains(stage));
        last.map_or(0, |last| last + 1)
    }

    fn is_free(&self, tile: usize, stages: Stages) -> bool {
        self.used
            .get(tile)
            .is_none_or(|used| !used.intersects(stages))
    }

    fn take(&mut self, tile: usize, stages: Stages) {
        if tile >= self.used.len() {
            self.used.resize(tile + 1, Stages::NONE);
        }
        self.used[tile] |= stages;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(stages: &[usize]) -> Stages {
        stages
            .iter()
            .fold(Stages::NONE, |set, &n| set | Stages::one(n))
    }

    #[test]
    fn singles_fill_the_holes_blocks_leave() {
        let mut area = Area::default();
        assert_eq!([area.block(set(&[0])), area.block(set(&[0]))], [0, 2]);
        assert_eq!(area.end(0), 20);
        let singles: Vec<usize> = (0..13).map(|_| area.run(1, set(&[0]))).collect();
        assert_eq!(singles[..12], (4..16).collect::<Vec<_>>());
        assert_eq!(singles[12], 20);
    }

    #[test]
    fn the_ninth_block_starts_the_third_row() {
        let mut area = Area::default();
        let last = (0..9).map(|_| area.block(set(&[0]))).last();
        assert_eq!(last, Some(32));
        assert_eq!(area.end(0), 50);
    }

    #[test]
    fn stages_overlap_but_what_they_share_does_not() {
        let mut area = Area::with_blank();
        assert_eq!(area.run(10, set(&[0, 1])), 1);
        assert_eq!(area.run(5, set(&[0])), 11);
        assert_eq!(area.run(8, set(&[1])), 11);
        assert_eq!(area.run(2, set(&[0, 1])), 19);
        assert_eq!(area.run(3, set(&[0])), 16);
        assert_eq!([area.end(0), area.end(1)], [21, 21]);
    }

    #[test]
    fn what_no_stage_shows_takes_no_room_from_the_others() {
        let mut area = Area::default();
        area.reserve(8..9);
        area.run(2, Stages::NONE);
        assert_eq!(area.run(4, set(&[0])), 0);
        // Up to the reserved tile, which is in every stage.
        assert_eq!(area.end(0), 9);
    }
}
