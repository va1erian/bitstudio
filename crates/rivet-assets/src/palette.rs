//! Sharing four palettes between the colour sets of all sheets.

use crate::sheet::PALETTE_COLORS;

/// Palettes the hardware offers.
pub(crate) const PALETTES: usize = 4;

/// How many placements the exhaustive search tries before giving up.
const SEARCH_STEPS: u32 = 200_000;

/// Which palette each sheet uses, and what is in the palettes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Packing {
    /// The palette of each set, in the order the sets were given.
    pub palette_of: Vec<usize>,
    /// The colours of each palette from entry 1 on, at most 15.
    pub colors: [Vec<u16>; PALETTES],
}

/// Puts every colour set (at most 15 distinct colours each) wholly into one of
/// the four palettes, or returns `None` if no way to do so was found.
pub(crate) fn pack(sets: &[&[u16]]) -> Option<Packing> {
    // Large sets first: they are the hardest to place.
    let mut order: Vec<usize> = (0..sets.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(sets[i].len()), i));

    let palette_of = greedy(sets, &order).or_else(|| {
        let mut search = Search {
            sets,
            order: &order,
            palette_of: vec![0; sets.len()],
            steps: SEARCH_STEPS,
        };
        let found = search.place(0, &Default::default());
        found.then_some(search.palette_of)
    })?;

    // Colours are listed in the order the sheets were added, not placed.
    let mut colors: [Vec<u16>; PALETTES] = Default::default();
    for (set, &palette) in sets.iter().zip(&palette_of) {
        add(&mut colors[palette], set);
    }
    Some(Packing { palette_of, colors })
}

/// Places each set where it shares the most colours.
fn greedy(sets: &[&[u16]], order: &[usize]) -> Option<Vec<usize>> {
    let mut palettes: [Vec<u16>; PALETTES] = Default::default();
    let mut palette_of = vec![0; sets.len()];
    for &i in order {
        let best = (0..PALETTES)
            .filter(|&p| fits(&palettes[p], sets[i]))
            // Most overlap; else an unused palette; else the fullest one.
            .max_by_key(|&p| {
                let shared = shared(&palettes[p], sets[i]);
                let len = palettes[p].len();
                (shared, shared == 0 && len == 0, len, PALETTES - p)
            })?;
        add(&mut palettes[best], sets[i]);
        palette_of[i] = best;
    }
    Some(palette_of)
}

/// A backtracking search with a bounded number of steps.
struct Search<'a> {
    sets: &'a [&'a [u16]],
    order: &'a [usize],
    palette_of: Vec<usize>,
    steps: u32,
}

impl Search<'_> {
    fn place(&mut self, depth: usize, palettes: &[Vec<u16>; PALETTES]) -> bool {
        let Some(&i) = self.order.get(depth) else {
            return true;
        };
        for p in 0..PALETTES {
            if self.steps == 0 {
                return false;
            }
            if fits(&palettes[p], self.sets[i]) {
                self.steps -= 1;
                let mut next = palettes.clone();
                add(&mut next[p], self.sets[i]);
                self.palette_of[i] = p;
                if self.place(depth + 1, &next) {
                    return true;
                }
            }
            // Unused palettes are interchangeable: trying one is enough.
            if palettes[p].is_empty() {
                break;
            }
        }
        false
    }
}

fn shared(palette: &[u16], set: &[u16]) -> usize {
    set.iter().filter(|c| palette.contains(c)).count()
}

fn fits(palette: &[u16], set: &[u16]) -> bool {
    palette.len() + set.len() - shared(palette, set) <= PALETTE_COLORS
}

fn add(palette: &mut Vec<u16>, set: &[u16]) {
    for &color in set {
        if !palette.contains(&color) {
            palette.push(color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(colors: std::ops::Range<u16>) -> Vec<u16> {
        colors.collect()
    }

    fn pack_all(sets: &[Vec<u16>]) -> Option<Packing> {
        let sets: Vec<&[u16]> = sets.iter().map(Vec::as_slice).collect();
        let packing = pack(&sets)?;
        for (set, &palette) in sets.iter().zip(&packing.palette_of) {
            assert!(set.iter().all(|c| packing.colors[palette].contains(c)));
        }
        assert!(packing.colors.iter().all(|p| p.len() <= PALETTE_COLORS));
        Some(packing)
    }

    #[test]
    fn sheets_sharing_colours_share_a_palette() {
        let packing = pack_all(&[set(0..10), set(100..110), set(2..12)]).unwrap();
        assert_eq!(packing.palette_of, [0, 1, 0]);
        assert_eq!(packing.colors[0], set(0..12));
    }

    #[test]
    fn four_full_sets_fit_and_five_do_not() {
        let full: Vec<Vec<u16>> = (0..5).map(|i| set(i * 20..i * 20 + 15)).collect();
        assert!(pack_all(&full[..4]).is_some());
        assert_eq!(pack_all(&full), None);
    }

    #[test]
    fn the_search_rescues_what_greedy_cannot_place() {
        // Found by random trial: these fit, but placing each set where it
        // shares most leaves no room for a later one.
        let sets: Vec<Vec<u16>> = vec![
            vec![2, 9, 10, 11, 15, 20, 27, 30, 34],
            vec![2, 5, 6, 12, 19, 20, 23, 27, 34, 39],
            vec![2, 12, 24],
            vec![3, 7, 17, 21, 23, 31, 33, 35, 39],
            vec![3, 9, 10, 11, 12, 15, 25, 36, 38],
            vec![4, 6, 11, 16, 19, 22, 24, 29, 32, 39],
            vec![2, 4, 5, 13, 14, 23, 24, 34, 39],
            vec![24, 32, 33],
        ];
        let refs: Vec<&[u16]> = sets.iter().map(Vec::as_slice).collect();
        let mut order: Vec<usize> = (0..sets.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(sets[i].len()));
        assert_eq!(greedy(&refs, &order), None);
        assert!(pack_all(&sets).is_some());
    }

    #[test]
    fn a_hopeless_input_gives_up_in_bounded_work() {
        let sets: Vec<Vec<u16>> = (0..200).map(|i| set(i * 3..i * 3 + 2)).collect();
        assert_eq!(pack_all(&sets), None);
    }

    #[test]
    fn empty_sets_and_no_sets_are_fine() {
        assert!(pack_all(&[]).is_some());
        assert_eq!(pack_all(&[vec![]]).unwrap().palette_of, [0]);
    }
}
