//! Sharing tiles out to fewer palettes than joining them two by two gets to.
//!
//! A sheet that was drawn with six palettes has tiles that would go into several of them, and
//! joining may put such a tile where it leaves no room for others. Here each tile takes its place,
//! and whoever is then too much has to look for another one.

use super::{Set, size};
use crate::sheet::PALETTE_COLORS;

/// How often a tile takes a place before there is taken to be no way. Sheets drawn with as many
/// palettes as there are took 16000 at most, *measured* with those of Emberfall.
const MOST_TURNS: usize = 60_000;

/// A sequence of numbers without a pattern, the same each time.
struct Chance(u32);

impl Chance {
    /// The next one below `end`.
    fn below(&mut self, end: u32) -> u32 {
        // The numbers of Knuth's "quick and dirty" generator in "Numerical Recipes", 7.1.
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 16) % end
    }
}

fn union(sets: &[Set]) -> Set {
    sets.iter().fold(0, |all, set| all | set)
}

/// The colours of `count` palettes that hold all `sets`, of which none is within another, if a
/// way is found.
pub(super) fn fewer(sets: &[Set], count: usize) -> Option<Vec<Set>> {
    if size(union(sets)) > count * PALETTE_COLORS {
        return None;
    }
    let mut groups: Vec<Vec<Set>> = vec![Vec::new(); count];
    // Those with the most colours have the least choice.
    let mut waiting: Vec<Set> = sets.to_vec();
    waiting.sort_by_key(|&set| (std::cmp::Reverse(size(set)), set));
    let mut waiting = std::collections::VecDeque::from(waiting);
    let mut chance = Chance(1);
    for _ in 0..MOST_TURNS {
        let Some(set) = waiting.pop_front() else {
            break;
        };
        let colors: Vec<Set> = groups.iter().map(|group| union(group)).collect();
        let fits = |&at: &usize| size(colors[at] | set) <= PALETTE_COLORS;
        let common = |at: usize| size(colors[at] & set);
        let free = (0..count).filter(fits);
        if let Some(at) = free.max_by_key(|&at| (common(at), std::cmp::Reverse(at))) {
            groups[at].push(set);
            continue;
        }
        // Not always the likeliest one, or two sets could push each other out for ever.
        let at = (0..count).max_by_key(|&at| common(at) as u32 * 4 + chance.below(24))?;
        waiting.extend(push_out(&mut groups[at], set));
    }
    waiting
        .is_empty()
        .then(|| groups.iter().map(|group| union(group)).collect())
}

/// Puts `set` into a group, and returns what has no room beside it any more.
fn push_out(group: &mut Vec<Set>, set: Set) -> Vec<Set> {
    let mut others = std::mem::replace(group, vec![set]);
    others.sort_by_key(|other| std::cmp::Reverse(size(other & set)));
    let mut colors = set;
    let mut out = Vec::new();
    for other in others {
        if size(colors | other) <= PALETTE_COLORS {
            colors |= other;
            group.push(other);
        } else {
            out.push(other);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::merge;
    use super::*;

    /// Tiles of 3 to 7 colours from palettes that share some, as of a sheet drawn with them.
    fn drawn(palettes: &[Set], chance: &mut Chance) -> Vec<Set> {
        let tile = |palette: Set, chance: &mut Chance| {
            let (mut set, colors): (Set, usize) = (0, 3 + chance.below(5) as usize);
            while size(set) < colors {
                set |= palette & 1 << chance.below(128);
            }
            set
        };
        let all = palettes.iter().flat_map(|&palette| [palette; 14]);
        all.map(|palette| tile(palette, chance)).collect()
    }

    #[test]
    fn a_sheet_gets_the_palettes_it_was_drawn_with() {
        let mut worse = 0;
        for seed in 1..12 {
            let chance = &mut Chance(seed);
            // Six palettes of 15 from 48 colours.
            let palettes = [(); 6].map(|()| {
                let mut set: Set = 0;
                while size(set) < PALETTE_COLORS {
                    set |= 1 << (1 + chance.below(48));
                }
                set
            });
            let tiles = drawn(&palettes, chance);
            let joined = merge(&tiles);
            worse += usize::from(joined.len() > palettes.len());
            let found = fewer(&tiles, palettes.len()).unwrap();
            assert!(found.iter().all(|&group| size(group) <= PALETTE_COLORS));
            let has_place = |tile: &Set| found.iter().any(|group| tile & !group == 0);
            assert!(tiles.iter().all(has_place));
        }
        assert!(worse > 0, "joining finds all of them too");
    }

    #[test]
    fn there_is_not_always_a_way() {
        let apart = [0x7FFF << 1, 0x7FFF << 16, 0x7FFF << 31];
        assert_eq!(fewer(&apart, 2), None);
        assert_eq!(fewer(&apart, 3).unwrap().len(), 3);
        assert_eq!(fewer(&[], 1), Some(vec![0]));
    }
}
