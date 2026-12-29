//! The ways of choosing a palette for each need, from the cheapest on.

use std::cmp::Reverse;

use super::{Need, Palette, Place, Room};
use crate::sheet::PALETTE_COLORS;

/// How many placements the exhaustive search tries before giving up.
const SEARCH_STEPS: u32 = 50_000;

/// How often [`widest_first`] starts again with another need in front.
const RESTARTS: usize = 10;

/// What is in the palettes and where each need went, in the order of the needs.
pub(super) struct Found {
    pub palettes: Vec<Palette>,
    pub places: Vec<Place>,
}

impl Found {
    fn empty(needs: usize, room: Room) -> Found {
        Found {
            palettes: vec![Palette(vec![[None; PALETTE_COLORS]; room.stages]); room.palettes],
            places: vec![Place::default(); needs],
        }
    }
}

/// Large sets first: they are the hardest to place.
pub(super) fn largest_first(needs: &[Need]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..needs.len()).collect();
    order.sort_by_key(|&i| (Reverse(needs[i].colors.len()), i));
    order
}

/// Places each need of `order` where it shares the most colours. The error is
/// the position in `order` of the first that fits nowhere.
pub(super) fn greedy(needs: &[Need], order: &[usize], room: Room) -> Result<Found, usize> {
    let mut found = Found::empty(needs.len(), room);
    for (at, &i) in order.iter().enumerate() {
        let need = needs[i];
        let palettes = &mut found.palettes;
        let mut choices: Vec<usize> = (0..room.palettes).collect();
        // Most overlap; else an unused palette; else the fullest one.
        choices.sort_by_cached_key(|&p| {
            let shared = palettes[p].shared(need);
            let len = palettes[p].len(need.stages);
            Reverse((shared, shared == 0 && len == 0, len, room.palettes - p))
        });
        // The entries of a copy placed before, if a palette has them free.
        let copy = need.twins.and_then(|_| {
            let placed = order[..at].iter();
            let mut copies = placed.filter(|&&j| needs[j].twins == need.twins);
            let entries = &found.places[*copies.next()?].entries;
            let palette = choices
                .iter()
                .copied()
                .find(|&p| palettes[p].add_at(need, entries))?;
            Some(Place {
                palette,
                entries: entries.clone(),
            })
        });
        if let Some(place) = copy {
            found.places[i] = place;
            continue;
        }
        let place = |p: usize| {
            let entries = palettes[p].add(need)?;
            Some(Place {
                palette: p,
                entries,
            })
        };
        found.places[i] = choices.into_iter().find_map(place).ok_or(at)?;
    }
    Ok(found)
}

/// Sets shown in many stages first. Such a set has one palette in all of them,
/// so the sets of a single stage must not take the numbers it needs.
fn widest_order(needs: &[Need]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..needs.len()).collect();
    order.sort_by_key(|&i| {
        let need = needs[i];
        (Reverse((need.stages.count(), need.colors.len())), i)
    });
    order
}

/// [`greedy`] from the widely shared sets, starting again with whatever fitted
/// nowhere in front.
pub(super) fn widest_first(needs: &[Need], room: Room) -> Option<Found> {
    let mut order = widest_order(needs);
    for _ in 0..=RESTARTS {
        match greedy(needs, &order, room) {
            Ok(found) => return Some(found),
            Err(at) => order[..=at].rotate_right(1),
        }
    }
    None
}

/// Whether one pass in either order places everything. It is cheap enough to
/// ask once for every need, to find out which one is in the way.
pub(crate) fn packs_at_once(needs: &[Need], room: Room) -> bool {
    [largest_first(needs), widest_order(needs)]
        .iter()
        .any(|order| greedy(needs, order, room).is_ok())
}

/// The need that finds no room when the widely shared ones choose first.
pub(crate) fn stuck(needs: &[Need], room: Room) -> Option<usize> {
    let order = widest_order(needs);
    greedy(needs, &order, room).err().map(|at| order[at])
}

/// A backtracking search with a bounded number of steps.
pub(super) fn search(needs: &[Need], order: &[usize], room: Room) -> Option<Found> {
    let Found {
        palettes,
        mut places,
    } = Found::empty(needs.len(), room);
    let mut search = Search {
        needs,
        order,
        places: &mut places,
        steps: SEARCH_STEPS,
    };
    let palettes = search.place(0, palettes)?;
    Some(Found { palettes, places })
}

struct Search<'a> {
    needs: &'a [Need<'a>],
    order: &'a [usize],
    places: &'a mut [Place],
    steps: u32,
}

impl Search<'_> {
    fn place(&mut self, depth: usize, palettes: Vec<Palette>) -> Option<Vec<Palette>> {
        let Some(&i) = self.order.get(depth) else {
            return Some(palettes);
        };
        for p in 0..palettes.len() {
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
