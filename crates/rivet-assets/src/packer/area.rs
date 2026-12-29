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

    /// From here on `stages` take tiles too. To those that had none yet, nothing is full.
    fn enter(&mut self, stages: Stages) {
        if !stages.within(self.stages) {
            self.full = 0;
        }
        self.stages |= stages;
    }

    /// Takes the first `len` tiles in a row that are free in `stages`, and
    /// returns the first of them.
    pub fn run(&mut self, len: usize, stages: Stages) -> usize {
        self.enter(stages);
        while self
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
        self.enter(stages);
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

    /// Takes the first `width` x `height` tiles, at most 8 each, of the Super Nintendo
    /// sprite area that are free in `stages`, and returns the top left one. The two pages
    /// of the area, of 16 rows each, share no picture: the second half of a 16x16 sprite
    /// wraps in its own (fullsnes, "SNES PPU Sprites (OBJs)").
    pub fn rectangle(&mut self, width: usize, height: usize, stages: Stages) -> usize {
        self.enter(stages);
        let tiles = |first: usize| {
            let rows = (0..height).map(move |y| first + y * SNES_ROW);
            rows.flat_map(move |row| row..row + width)
        };
        let rows = self.full / SNES_ROW..;
        let rows = rows.filter(|row| row % SNES_ROW + height <= SNES_ROW);
        let mut places =
            rows.flat_map(|row| (0..=SNES_ROW - width).map(move |x| row * SNES_ROW + x));
        let free = |first: &usize| tiles(*first).all(|tile| self.is_free(tile, stages));
        // Everything past the last tile in use is free.
        let first = places.find(free).unwrap_or(self.used.len());
        tiles(first).for_each(|tile| self.take(tile, stages));
        first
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

    /// The tiles that a stage uses.
    pub fn used_in(&self, stage: usize) -> impl Iterator<Item = usize> {
        let used = self.used.iter().enumerate();
        used.filter(move |(_, used)| used.contains(stage))
            .map(|(tile, _)| tile)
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
    fn rectangles_stay_in_a_row_and_in_a_page() {
        let mut area = Area::default();
        let one = set(&[0]);
        let mut wide = |count| {
            (0..count)
                .map(|_| area.rectangle(3, 7, one))
                .collect::<Vec<_>>()
        };
        assert_eq!(wide(6), [0, 3, 6, 9, 12, 7 * 16]);
        // Two rows of them, and two rows of tiles that hold none.
        assert_eq!(wide(5)[4], 256);
        assert_eq!(area.run(1, one), 15, "what they leave is not lost");
        assert_eq!(area.rectangle(3, 7, set(&[1])), 0);
    }

    #[test]
    fn a_stage_that_comes_later_begins_at_the_start() {
        let mut area = Area::with_blank();
        assert_eq!([10, 10].map(|len| area.run(len, set(&[0]))), [1, 11]);
        assert_eq!([10, 10].map(|len| area.run(len, set(&[1]))), [1, 11]);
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
