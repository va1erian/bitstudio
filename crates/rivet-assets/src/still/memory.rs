//! Finding room for a picture in a console's video memory.

use std::ops::Range;

use rivet_mir::assets::Load;

use crate::AssetError;
use crate::encode::TILE_BYTES;

/// The tiles of video memory that a picture may have, rising.
pub(super) struct Free(Vec<usize>);

impl Free {
    /// Those of `open` that are not `kept`.
    pub fn new(open: impl IntoIterator<Item = Range<usize>>, kept: &[Range<usize>]) -> Free {
        let tiles = open.into_iter().flatten();
        Free(
            tiles
                .filter(|tile| kept.iter().all(|kept| !kept.contains(tile)))
                .collect(),
        )
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Takes the last `length` tiles in a row, and gives the first of them.
    pub fn take_run(&mut self, length: usize) -> Option<usize> {
        let runs = self.0.windows(length);
        let at = runs
            .enumerate()
            .rev()
            .find_map(|(at, run)| (run[length - 1] - run[0] == length - 1).then_some(at))?;
        let first = self.0[at];
        self.0.drain(at..at + length);
        Some(first)
    }

    /// Takes the first `count` tiles.
    pub fn take(&mut self, count: usize) -> Result<Vec<usize>, AssetError> {
        if count > self.0.len() {
            return Err(too_many(count - self.0.len()));
        }
        Ok(self.0.drain(..count).collect())
    }

    /// The first of every two in a row that make a tile of 64 bytes.
    pub fn pairs(&self) -> impl Iterator<Item = usize> {
        let pairs = self.0.windows(2);
        let whole = pairs.filter(|pair| pair[0].is_multiple_of(2) && pair[1] == pair[0] + 1);
        whole.map(|pair| pair[0])
    }
}

/// That so many tiles find no room.
pub(super) fn too_many(missing: usize) -> AssetError {
    AssetError::new(format!(
        "it takes {missing} tiles more than the letters leave of video memory; make it less high, \
         or give letters fewer tiles"
    ))
}

/// What goes to video memory.
#[derive(Default)]
pub(super) struct Upload {
    pub bytes: Vec<u8>,
    pub loads: Vec<Load>,
}

impl Upload {
    /// Adds whole tiles that go to `to` and the tiles behind it.
    pub fn add(&mut self, to: usize, bytes: &[u8]) {
        let from = (self.bytes.len() / TILE_BYTES) as u16;
        let (to, count) = (to as u16, (bytes.len() / TILE_BYTES) as u16);
        self.bytes.extend(bytes);
        match self.loads.last_mut() {
            Some(last) if last.to + last.count == to => last.count += count,
            _ => self.loads.push(Load { from, to, count }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_are_taken_from_the_end_and_single_tiles_from_the_start() {
        let mut free = Free::new([1..20, 40..48], std::slice::from_ref(&(5..7)));
        assert_eq!(free.len(), 25);
        let runs: Vec<_> = (0..4).map(|_| free.take_run(8)).collect();
        assert_eq!(runs, [Some(40), Some(12), None, None]);
        // 1 to 4 and 7 to 11 are left.
        assert_eq!(free.pairs().collect::<Vec<_>>(), [2, 8, 10]);
        assert_eq!(free.take(5).unwrap(), [1, 2, 3, 4, 7]);
        assert_eq!(free.len(), 4);
        assert!(free.take(5).is_err());
    }

    #[test]
    fn tiles_behind_each_other_are_one_load() {
        let mut upload = Upload::default();
        for to in [3, 4, 9] {
            upload.add(to, &[to as u8; TILE_BYTES]);
        }
        let load = |from, to, count| Load { from, to, count };
        assert_eq!(upload.loads, [load(0, 3, 2), load(2, 9, 1)]);
        assert_eq!(upload.bytes.len(), 3 * TILE_BYTES);
    }
}
