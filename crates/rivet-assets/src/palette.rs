//! Sharing four palettes between the colour sets of all sheets.

use crate::sheet::PALETTE_COLORS;

/// Palettes the hardware offers.
pub(crate) const PALETTES: usize = 4;

/// How many placements the exhaustive search tries before giving up.
const SEARCH_STEPS: u32 = 50_000;

/// Colours that have to be in one palette, at most 15 different ones.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Need<'a> {
    pub colors: &'a [u16],
    /// The stages they are shown in, one bit each.
    pub stages: u32,
}

/// Where the colours of a [`Need`] ended up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Place {
    pub palette: usize,
    /// The palette entry (1..=15) of each colour.
    pub entries: Vec<u8>,
}

/// The colours after the transparent one.
type Colors = [Option<u16>; PALETTE_COLORS];

/// Which palette each need uses, and what is in the palettes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Packing {
    /// In the order the needs were given.
    pub places: Vec<Place>,
    /// The four palettes of each stage.
    pub stages: Vec<[Colors; PALETTES]>,
}

/// One of the four palettes, in every stage.
#[derive(Clone)]
struct Palette(Vec<Colors>);

impl Palette {
    fn in_stages(&self, stages: u32) -> impl Iterator<Item = &Colors> {
        let shown = move |(i, _): &(usize, &Colors)| stages >> i & 1 == 1;
        self.0.iter().enumerate().filter(shown).map(|(_, c)| c)
    }

    /// How many of the stages have `color` at a position, unless another
    /// colour is in the way in one of them.
    fn matches(&self, at: usize, color: u16, stages: u32) -> Option<usize> {
        self.in_stages(stages).try_fold(0, |count, colors| {
            (colors[at].is_none_or(|c| c == color))
                .then(|| count + usize::from(colors[at].is_some()))
        })
    }

    /// The position where most stages have `color` already.
    fn best(&self, color: u16, stages: u32) -> Option<(usize, usize)> {
        (0..PALETTE_COLORS)
            .filter_map(|at| Some((self.matches(at, color, stages)?, at)))
            .max_by_key(|&(count, at)| (count, PALETTE_COLORS - at))
    }

    /// How many colours are there already.
    fn shared(&self, need: Need) -> usize {
        let known = |&&color: &&u16| {
            let best = self.best(color, need.stages);
            best.is_some_and(|(count, _)| count > 0)
        };
        need.colors.iter().filter(known).count()
    }

    /// The most colours any of the stages has.
    fn len(&self, stages: u32) -> usize {
        let used = |colors: &Colors| colors.iter().flatten().count();
        self.in_stages(stages).map(used).max().unwrap_or(0)
    }

    fn is_empty(&self) -> bool {
        self.0.iter().flatten().all(Option::is_none)
    }

    /// Adds the colours, each at one position in all stages of the need, and
    /// returns their entries; or changes nothing if they do not fit.
    fn add(&mut self, need: Need) -> Option<Vec<u8>> {
        let before = self.clone();
        let mut entries = vec![0; need.colors.len()];
        // Colours that are there choose first, so that no new one takes the
        // position a known one needs in another stage.
        for known in [true, false] {
            for (entry, &color) in entries.iter_mut().zip(need.colors) {
                if *entry != 0 {
                    continue;
                }
                match self.best(color, need.stages) {
                    Some((0, _)) if known => {}
                    Some((_, at)) => {
                        *entry = at as u8 + 1;
                        self.set(at, color, need.stages);
                    }
                    None => {
                        *self = before;
                        return None;
                    }
                }
            }
        }
        Some(entries)
    }

    fn set(&mut self, at: usize, color: u16, stages: u32) {
        for (i, colors) in self.0.iter_mut().enumerate() {
            if stages >> i & 1 == 1 {
                colors[at] = Some(color);
            }
        }
    }
}

/// Puts every need wholly into one of the four palettes, or returns `None` if
/// no way to do so was found. Needs that no stage has in common do not
/// compete.
pub(crate) fn pack(needs: &[Need], stages: usize) -> Option<Packing> {
    // Large sets first: they are the hardest to place.
    let mut order: Vec<usize> = (0..needs.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(needs[i].colors.len()), i));
    let empty: [Palette; PALETTES] =
        std::array::from_fn(|_| Palette(vec![[None; PALETTE_COLORS]; stages]));

    let mut search = Search {
        needs,
        order: &order,
        places: vec![Place::default(); needs.len()],
        steps: SEARCH_STEPS,
    };
    let palettes = greedy(&mut search, empty.clone()).or_else(|| search.place(0, empty))?;
    let stages = (0..stages)
        .map(|stage| std::array::from_fn(|p| palettes[p].0[stage]))
        .collect();
    Some(Packing {
        places: search.places,
        stages,
    })
}

/// Places each need where it shares the most colours.
fn greedy(search: &mut Search, mut palettes: [Palette; PALETTES]) -> Option<[Palette; PALETTES]> {
    for &i in search.order {
        let need = search.needs[i];
        let mut choices: Vec<usize> = (0..PALETTES).collect();
        // Most overlap; else an unused palette; else the fullest one.
        choices.sort_by_key(|&p| {
            let shared = palettes[p].shared(need);
            let len = palettes[p].len(need.stages);
            std::cmp::Reverse((shared, shared == 0 && len == 0, len, PALETTES - p))
        });
        let place = |p: usize| {
            let entries = palettes[p].add(need)?;
            Some(Place {
                palette: p,
                entries,
            })
        };
        search.places[i] = choices.into_iter().find_map(place)?;
    }
    Some(palettes)
}

/// A backtracking search with a bounded number of steps.
struct Search<'a> {
    needs: &'a [Need<'a>],
    order: &'a [usize],
    places: Vec<Place>,
    steps: u32,
}

impl Search<'_> {
    fn place(
        &mut self,
        depth: usize,
        palettes: [Palette; PALETTES],
    ) -> Option<[Palette; PALETTES]> {
        let Some(&i) = self.order.get(depth) else {
            return Some(palettes);
        };
        for p in 0..PALETTES {
            if self.steps == 0 {
                return None;
            }
            self.steps -= 1;
            let mut next = palettes.clone();
            if let Some(entries) = next[p].add(self.needs[i]) {
                self.places[i] = Place {
                    palette: p,
                    entries,
                };
                if let Some(found) = self.place(depth + 1, next) {
                    return Some(found);
                }
            }
            // Unused palettes are interchangeable: trying one is enough.
            if palettes[p].is_empty() {
                break;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(colors: std::ops::Range<u16>) -> Vec<u16> {
        colors.collect()
    }

    /// Packs sets with their stages and checks that all are where it says.
    fn pack_stages(sets: &[(Vec<u16>, u32)], stages: usize) -> Option<Packing> {
        let needs: Vec<Need> = sets
            .iter()
            .map(|(colors, stages)| Need {
                colors,
                stages: *stages,
            })
            .collect();
        let packing = pack(&needs, stages)?;
        for (need, place) in needs.iter().zip(&packing.places) {
            for (&color, &entry) in need.colors.iter().zip(&place.entries) {
                for (i, palettes) in packing.stages.iter().enumerate() {
                    if need.stages >> i & 1 == 1 {
                        let found = palettes[place.palette][usize::from(entry) - 1];
                        assert_eq!(found, Some(color));
                    }
                }
            }
        }
        Some(packing)
    }

    fn pack_all(sets: &[Vec<u16>]) -> Option<Packing> {
        let sets: Vec<_> = sets.iter().map(|s| (s.clone(), 1)).collect();
        pack_stages(&sets, 1)
    }

    fn palettes(packing: &Packing) -> Vec<usize> {
        packing.places.iter().map(|p| p.palette).collect()
    }

    #[test]
    fn sheets_sharing_colours_share_a_palette() {
        let packing = pack_all(&[set(0..10), set(100..110), set(2..12)]).unwrap();
        assert_eq!(palettes(&packing), [0, 1, 0]);
        let first: Vec<u16> = packing.stages[0][0].iter().flatten().copied().collect();
        assert_eq!(first, set(0..12));
    }

    #[test]
    fn four_full_sets_fit_and_five_do_not() {
        let full: Vec<Vec<u16>> = (0..5).map(|i| set(i * 20..i * 20 + 15)).collect();
        assert!(pack_all(&full[..4]).is_some());
        assert_eq!(pack_all(&full), None);
    }

    #[test]
    fn each_stage_has_its_own_palettes() {
        // Three full sets everywhere, and one of its own for each stage.
        let mut sets: Vec<_> = (0..3).map(|i| (set(i * 20..i * 20 + 15), 0b111)).collect();
        sets.extend((0..3).map(|i| (set(i * 20 + 100..i * 20 + 115), 1 << i)));
        assert!(pack_stages(&sets, 3).is_some());
        sets.push((set(200..201), 0b100));
        assert_eq!(pack_stages(&sets, 3), None);
    }

    #[test]
    fn a_colour_has_one_entry_in_all_stages_of_its_sheet() {
        // The last set meets different neighbours in the two stages.
        let sets = [(set(0..8), 0b01), (set(4..12), 0b10), (set(4..8), 0b11)];
        assert!(pack_stages(&sets, 2).is_some());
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
        let needs: Vec<Need> = sets
            .iter()
            .map(|colors| Need { colors, stages: 1 })
            .collect();
        let mut order: Vec<usize> = (0..sets.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(sets[i].len()));
        let mut search = Search {
            needs: &needs,
            order: &order,
            places: vec![Place::default(); sets.len()],
            steps: 0,
        };
        let empty = std::array::from_fn(|_| Palette(vec![[None; PALETTE_COLORS]]));
        assert!(greedy(&mut search, empty).is_none());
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
        assert_eq!(palettes(&pack_all(&[vec![]]).unwrap()), [0]);
    }
}
