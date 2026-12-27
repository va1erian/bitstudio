//! Which of a program's stages have something, such as a sheet or a tile.

use std::ops::{BitOr, BitOrAssign};

use rivet_mir::assets::Assets;

/// A set of stages, numbered from 0: one bit each.
///
/// Its width is kept here alone, and checked against the most stages a
/// program has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stages(u128);

const _: () = assert!(Assets::MAX_STAGES <= u128::BITS as usize);

impl Stages {
    /// No stage.
    pub const NONE: Stages = Stages(0);
    /// Every stage a program could have.
    pub const EVERY: Stages = Stages(u128::MAX);

    /// The stage `number`, below [`Assets::MAX_STAGES`].
    pub const fn one(number: usize) -> Stages {
        Stages(1 << number)
    }

    /// The first `count` stages, from 1 to [`Assets::MAX_STAGES`].
    pub const fn first(count: usize) -> Stages {
        Stages(u128::MAX >> (u128::BITS as usize - count))
    }

    pub const fn contains(self, number: usize) -> bool {
        self.0 >> number & 1 == 1
    }

    /// The numbers of its stages, rising.
    pub fn numbers(self) -> impl Iterator<Item = usize> {
        // From one to the next: most sets have a few of many stages, and the
        // search for palettes goes through them all the time.
        std::iter::successors(Some(self.0), |left| Some(left & left.wrapping_sub(1)))
            .take_while(|&left| left != 0)
            .map(|left| left.trailing_zeros() as usize)
    }

    /// Whether a stage is in both.
    pub const fn intersects(self, other: Stages) -> bool {
        self.0 & other.0 != 0
    }

    /// Whether every stage of this set is in `other`.
    pub const fn within(self, other: Stages) -> bool {
        self.0 & !other.0 == 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// A bit for each stage, the first the lowest.
    pub const fn bits(self) -> u128 {
        self.0
    }

    /// How many stages there are in it.
    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

impl BitOr for Stages {
    type Output = Stages;

    fn bitor(self, other: Stages) -> Stages {
        Stages(self.0 | other.0)
    }
}

impl BitOrAssign for Stages {
    fn bitor_assign(&mut self, other: Stages) {
        self.0 |= other.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_stage_is_a_stage_like_any_other() {
        let all = Stages::first(Assets::MAX_STAGES);
        let last = Stages::one(Assets::MAX_STAGES - 1);
        assert!(all.contains(Assets::MAX_STAGES - 1) && last.within(all));
        assert!(!last.intersects(Stages::first(Assets::MAX_STAGES - 1)));
        assert_eq!(all.count() as usize, Assets::MAX_STAGES);
        assert!(all.numbers().eq(0..Assets::MAX_STAGES));
    }

    #[test]
    fn the_numbers_of_a_set_are_its_stages() {
        let set = Stages::one(3) | Stages::one(64) | Stages::one(127);
        assert_eq!(set.numbers().collect::<Vec<_>>(), [3, 64, 127]);
        assert_eq!(Stages::NONE.numbers().next(), None);
    }
}
