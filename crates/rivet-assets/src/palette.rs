//! Sharing the palettes of a machine between the colour sets of all sheets.

mod attempts;

use attempts::{Found, greedy, largest_first, search, widest_first};
pub(crate) use attempts::{packs_at_once, stuck};

use crate::sheet::PALETTE_COLORS;
use crate::stage_set::Stages;

/// How much there is to fill.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room {
    /// The palettes that a stage has.
    pub palettes: usize,
    /// The stages, 1 in a program that has none.
    pub stages: usize,
}

/// Colours that have to be in one palette, at most 15 different ones.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Need<'a> {
    pub colors: &'a [u16],
    /// The stages they are shown in.
    pub stages: Stages,
    /// Needs with the same number are recoloured copies: their colours
    /// correspond one by one, and their tiles are stored once if the entries
    /// do too.
    pub twins: Option<usize>,
}

/// Where the colours of a [`Need`] ended up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Place {
    pub palette: usize,
    /// The palette entry (1..=15) of each colour.
    pub entries: Vec<u8>,
}

/// The colours after the transparent one.
pub(crate) type Colors = [Option<u16>; PALETTE_COLORS];

/// Which palette each need uses, and what is in the palettes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Packing {
    /// In the order the needs were given.
    pub places: Vec<Place>,
    /// The palettes of each stage.
    pub stages: Vec<Vec<Colors>>,
}

/// One of the palettes, in every stage.
#[derive(Clone)]
struct Palette(Vec<Colors>);

impl Palette {
    fn in_stages(&self, stages: Stages) -> impl Iterator<Item = &Colors> {
        stages.numbers().map(|i| &self.0[i])
    }

    /// How many of the stages have `color` at a position, unless another
    /// colour is in the way in one of them.
    fn matches(&self, at: usize, color: u16, stages: Stages) -> Option<usize> {
        self.in_stages(stages).try_fold(0, |count, colors| {
            (colors[at].is_none_or(|c| c == color))
                .then(|| count + usize::from(colors[at].is_some()))
        })
    }

    /// The position where most stages have `color` already.
    fn best(&self, color: u16, stages: Stages) -> Option<(usize, usize)> {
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
    fn len(&self, stages: Stages) -> usize {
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

    /// Adds the colours at exactly these entries, or changes nothing if one
    /// of them is taken.
    fn add_at(&mut self, need: Need, entries: &[u8]) -> bool {
        let free = |(&color, &entry): (&u16, &u8)| {
            let at = usize::from(entry) - 1;
            self.matches(at, color, need.stages).is_some()
        };
        let fits = need.colors.iter().zip(entries).all(free);
        if fits {
            for (&color, &entry) in need.colors.iter().zip(entries) {
                self.set(usize::from(entry) - 1, color, need.stages);
            }
        }
        fits
    }

    fn set(&mut self, at: usize, color: u16, stages: Stages) {
        for i in stages.numbers() {
            self.0[i][at] = Some(color);
        }
    }
}

/// Puts every need wholly into one of the palettes, or returns `None` if
/// no way to do so was found. Needs that no stage has in common do not
/// compete.
pub(crate) fn pack(needs: &[Need], room: Room) -> Option<Packing> {
    // Copies get the same entries if a single pass can give them those;
    // otherwise they are placed like any other sets.
    let copies = needs.iter().any(|need| need.twins.is_some());
    let alike = copies.then(|| {
        let order = largest_first(needs);
        let found = greedy(needs, &order, room).ok();
        found.or_else(|| widest_first(needs, room))
    });
    let found = alike.flatten().or_else(|| apart(needs, room))?;
    Some(Packing {
        stages: (0..room.stages)
            .map(|stage| found.palettes.iter().map(|p| p.0[stage]).collect())
            .collect(),
        places: found.places,
    })
}

/// Packs the needs without regard to which are copies.
fn apart(needs: &[Need], room: Room) -> Option<Found> {
    let needs: Vec<Need> = needs
        .iter()
        .map(|&need| Need {
            twins: None,
            ..need
        })
        .collect();
    // The order matters: a later attempt only gets what every earlier one gave
    // up on, so improving one never moves the colours of a program that packed.
    let order = largest_first(&needs);
    greedy(&needs, &order, room)
        .ok()
        .or_else(|| search(&needs, &order, room))
        .or_else(|| widest_first(&needs, room))
}

#[cfg(test)]
mod tests {
    use super::attempts::{greedy, largest_first, search};
    use super::*;

    /// The room of a machine with four palettes.
    fn four(stages: usize) -> Room {
        Room {
            palettes: 4,
            stages,
        }
    }

    fn set(colors: std::ops::Range<u16>) -> Vec<u16> {
        colors.collect()
    }

    /// The stages whose bits are set.
    fn stages_of(bits: u32) -> Stages {
        let numbers = (0..32).filter(|n| bits >> n & 1 == 1);
        numbers.fold(Stages::NONE, |set, n| set | Stages::one(n))
    }

    /// Packs sets with their stages and checks that all are where it says.
    fn pack_stages(sets: &[(Vec<u16>, u32)], stages: usize) -> Option<Packing> {
        let needs: Vec<Need> = sets
            .iter()
            .map(|(colors, stages)| Need {
                colors,
                stages: stages_of(*stages),
                twins: None,
            })
            .collect();
        let packing = pack(&needs, four(stages))?;
        for (need, place) in needs.iter().zip(&packing.places) {
            for (&color, &entry) in need.colors.iter().zip(&place.entries) {
                for (i, palettes) in packing.stages.iter().enumerate() {
                    if need.stages.contains(i) {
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
            .map(|colors| Need {
                colors,
                stages: Stages::one(0),
                twins: None,
            })
            .collect();
        assert!(greedy(&needs, &largest_first(&needs), four(1)).is_err());
        assert!(pack_all(&sets).is_some());
    }

    #[test]
    fn widely_shared_sets_choose_first_if_all_else_fails() {
        // Cut down from a game: a set of every stage and two of some, among
        // sets of one stage that take their numbers if the large ones choose
        // first, too many of them for the search to go back far enough.
        let sets = [
            (vec![0, 1, 2], 0b000001),
            (vec![3, 4, 5], 0b000010),
            (vec![6, 7, 8], 0b000100),
            (vec![9, 10, 11], 0b000100),
            (vec![9, 12, 13], 0b111111),
            (
                vec![14, 15, 16, 17, 18, 19, 20, 21, 3, 22, 23, 24, 25],
                0b001000,
            ),
            (
                vec![26, 27, 14, 15, 16, 28, 29, 17, 30, 18, 31, 32, 3],
                0b001000,
            ),
            (
                vec![33, 14, 15, 34, 20, 35, 17, 3, 36, 22, 24, 21, 19],
                0b010000,
            ),
            (
                vec![33, 14, 15, 37, 38, 39, 34, 40, 35, 41, 10, 36, 42],
                0b010000,
            ),
            (vec![7, 8, 43, 44], 0b100000),
            (vec![10, 11, 14, 6], 0b100000),
            (
                vec![45, 46, 47, 48, 49, 50, 51, 52, 53, 24, 54, 55, 56],
                0b011000,
            ),
            (
                vec![45, 46, 9, 53, 50, 51, 49, 47, 52, 24, 54, 55, 56, 57],
                0b010000,
            ),
        ];
        let needs: Vec<Need> = sets
            .iter()
            .map(|(colors, stages)| Need {
                colors,
                stages: stages_of(*stages),
                twins: None,
            })
            .collect();
        let order = largest_first(&needs);
        assert!(greedy(&needs, &order, four(6)).is_err());
        assert!(search(&needs, &order, four(6)).is_none());
        assert!(pack_stages(&sets, 6).is_some());
    }

    /// Packs sets given with their stages and, for copies, a shared number.
    fn pack_twins(sets: &[(Vec<u16>, u32, Option<usize>)], stages: usize) -> Vec<Place> {
        let needs: Vec<Need> = sets
            .iter()
            .map(|(colors, stages, twins)| Need {
                colors,
                stages: stages_of(*stages),
                twins: *twins,
            })
            .collect();
        pack(&needs, four(stages)).expect("it fits").places
    }

    #[test]
    fn a_recoloured_copy_gets_the_entries_of_the_first() {
        // The colour the first shares with its neighbour is at entry 1, so its
        // entries are not in the order of its colours.
        let sets = [
            (set(0..5), 0b01, None),
            (vec![10, 11, 0], 0b01, Some(1)),
            (vec![20, 21, 22], 0b10, Some(1)),
        ];
        let places = pack_twins(&sets, 2);
        assert_eq!(places[1].entries, places[2].entries);
        assert_ne!(places[2].entries, [1, 2, 3]);
    }

    #[test]
    fn a_copy_that_cannot_have_the_same_entries_is_placed_like_any_set() {
        // Entry 1 is taken in all four palettes of the copy's stage.
        let mut sets = vec![(set(0..1), 0b01, Some(0)), (set(1..2), 0b10, Some(0))];
        sets.extend((0..4).map(|i| (set(i * 20 + 100..i * 20 + 114), 0b10, None)));
        let places = pack_twins(&sets, 2);
        assert_eq!(places[0].entries, [1]);
        assert_eq!(places[1].entries, [15]);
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
