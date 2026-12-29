//! Dividing the tiles of a sheet with many colours between palettes.

mod fewer;

use rivet_mir::Target;

use crate::AssetError;
use crate::sheet::{Indexed, PALETTE_COLORS};

/// The colour numbers of a sheet that a tile uses, one bit each.
type Set = u128;

/// No machine has room for more tiles, so no useful sheet has more colour sets.
const MOST_SETS: usize = 1536;

/// Tiles that share a palette.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Groups {
    /// The colour numbers (from 1) of each group, at most 15.
    pub colors: Vec<Vec<u8>>,
    /// The group of each tile.
    pub of_tile: Vec<usize>,
}

fn colors_of(image: &Indexed, tile: usize) -> Set {
    let columns = image.width / 8;
    let pixels = image.region(tile % columns * 8, tile / columns * 8, 8, 8);
    let bits = pixels.iter().filter(|&&p| p != 0);
    bits.fold(0, |set, &p| set | 1 << p)
}

fn size(set: Set) -> usize {
    set.count_ones() as usize
}

/// Divides the tiles of `image` so that the colours of each group fit in a
/// palette. A sheet of at most 15 colours is one group. Others may have as many as `target` has
/// palettes, less one for letters and windows; there are only more if no way was found.
pub(crate) fn divide(label: &str, image: &Indexed, target: Target) -> Result<Groups, AssetError> {
    let count = image.pixels.len() / 64;
    if image.colors.len() <= PALETTE_COLORS {
        return Ok(Groups {
            colors: vec![(1..=image.colors.len() as u8).collect()],
            of_tile: vec![0; count],
        });
    }
    let tiles: Vec<Set> = (0..count).map(|tile| colors_of(image, tile)).collect();
    if let Some(tile) = tiles.iter().position(|&set| size(set) > PALETTE_COLORS) {
        return Err(AssetError::new(format!(
            "{label}: tile {tile} uses {} colours; at most {PALETTE_COLORS} fit in a palette",
            size(tiles[tile])
        )));
    }
    let distinct: std::collections::HashSet<Set> = tiles.iter().copied().collect();
    if distinct.len() > MOST_SETS {
        return Err(AssetError::new(format!(
            "{label} has more different tiles than video memory holds"
        )));
    }
    let groups = at_most(target.cell_palettes().len() - 1, &tiles);
    let of_tile = tiles
        .iter()
        .map(|&set| groups.iter().position(|&g| set & !g == 0).unwrap_or(0))
        .collect();
    let members = |&set: &Set| (1..128).filter(|n| set >> n & 1 == 1).collect();
    Ok(Groups {
        colors: groups.iter().map(members).collect(),
        of_tile,
    })
}

/// The colours of the groups of tiles, of which there are at most `wanted` if that can be.
fn at_most(wanted: usize, tiles: &[Set]) -> Vec<Set> {
    let mut groups = merge(tiles);
    if groups.len() > wanted {
        let sets = widest(tiles);
        while groups.len() > wanted
            && let Some(better) = fewer::fewer(&sets, groups.len() - 1)
        {
            groups = better;
        }
    }
    groups
}

/// The colour sets that are not within another.
fn widest(tiles: &[Set]) -> Vec<Set> {
    let mut widest: Vec<Set> = Vec::new();
    for &set in tiles {
        if widest.iter().any(|&other| set & !other == 0) {
            continue;
        }
        widest.retain(|&other| other & !set != 0);
        widest.push(set);
    }
    widest
}

/// Joins colour sets, those with the most in common first, until no two fit
/// in a palette together.
fn merge(tiles: &[Set]) -> Vec<Set> {
    let mut groups = widest(tiles);
    loop {
        let pairs = (0..groups.len()).flat_map(|b| (0..b).map(move |a| (a, b)));
        let fits = |&(a, b): &(usize, usize)| size(groups[a] | groups[b]) <= PALETTE_COLORS;
        let best = pairs.filter(fits).max_by_key(|&(a, b)| {
            let common = size(groups[a] & groups[b]);
            // Among equals the pair that stays smallest, then the first.
            let left = PALETTE_COLORS - size(groups[a] | groups[b]);
            (common, left, std::cmp::Reverse((a, b)))
        });
        let Some((a, b)) = best else {
            return groups;
        };
        // `a` is before `b`, so removing `b` first leaves it in place.
        let joined = groups.remove(b) | groups.remove(a);
        groups.retain(|&g| g & !joined != 0);
        groups.push(joined);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(colors: std::ops::RangeInclusive<u32>) -> Set {
        colors.fold(0, |set, c| set | 1 << c)
    }

    #[test]
    fn tiles_of_two_full_palettes_find_their_group() {
        // Colours 1 to 15 and 13 to 27, in tiles of six colours each.
        let first = (1..=10).map(|c| set(c..=c + 5));
        let second = (13..=22).map(|c| set(c..=c + 5));
        let tiles: Vec<Set> = first.chain(second).collect();
        let mut groups = merge(&tiles);
        groups.sort_unstable();
        assert_eq!(groups, [set(1..=15), set(13..=27)]);
    }

    #[test]
    fn a_set_within_another_makes_no_group() {
        assert_eq!(merge(&[set(1..=3), set(1..=15), set(4..=5)]), [set(1..=15)]);
        assert_eq!(merge(&[]), []);
    }
}
