//! Placing things in a level, and what of them a camera would find.

use rivet_assets::{Life, MAX_PLACE, Map, Thing};

use super::Document;

/// A place in pixels of the level, which may lie outside it.
pub type Spot = (i32, i32);

/// A rectangle in pixels of the level: its corner and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// The corner at the upper left.
    pub at: Spot,
    /// Width and height.
    pub size: (i32, i32),
}

impl Area {
    /// Whether `spot` is in it.
    pub fn holds(&self, spot: Spot) -> bool {
        let inside = |at: i32, from: i32, size: i32| (from..from + size).contains(&at);
        inside(spot.0, self.at.0, self.size.0) && inside(spot.1, self.at.1, self.size.1)
    }

    /// The same with `margin` more on each side.
    pub fn grown(&self, margin: i32) -> Area {
        Area {
            at: (self.at.0 - margin, self.at.1 - margin),
            size: (self.size.0 + 2 * margin, self.size.1 + 2 * margin),
        }
    }
}

/// Whether a thing at `place` is there while the camera shows `screen`, as
/// `__things_look` in `rivet-compiler/src/prelude/look.rv` decides it.
pub fn is_there(place: Spot, life: Life, screen: &Area, margin: u16) -> bool {
    life == Life::Always || screen.grown(margin.into()).holds(place)
}

/// The things tool: what it places, and the thing it changes.
#[derive(Debug, Default)]
pub struct Placing {
    /// What a click on a free place puts there, but for its place.
    pub next: Option<Thing>,
    /// The thing that is chosen, by its position in the map.
    selected: Option<usize>,
    /// Where in the chosen thing the pointer holds it, and where that would be
    /// put.
    drag: Option<(Spot, Spot)>,
    /// Set when another thing was chosen, or none, since the last change.
    chosen_anew: bool,
}

impl Placing {
    /// The thing that is chosen, if it is still there.
    pub fn selected(&self, map: &Map) -> Option<usize> {
        self.selected.filter(|&index| index < map.things.len())
    }

    /// Chooses a thing, or none.
    pub fn select(&mut self, index: Option<usize>) {
        self.chosen_anew |= self.selected != index;
        self.selected = index;
        self.drag = None;
    }

    /// Whether the pointer holds a thing.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Where a thing of `map` is shown: a dragged one is under the pointer.
    pub fn place(&self, map: &Map, index: usize) -> Option<Spot> {
        let thing = map.things.get(index)?;
        Some(match self.drag {
            Some((_, to)) if self.selected == Some(index) => to,
            _ => (thing.x.into(), thing.y.into()),
        })
    }

    /// The primary button went down at `spot`, on the thing `hit` or on none:
    /// takes hold of the thing, or places the next one.
    pub fn press(&mut self, document: &mut Document, spot: Spot, hit: Option<usize>) {
        if let Some(index) = hit {
            self.select(Some(index));
            self.follow_kind(document.map(), index);
            if let Some(place) = self.place(document.map(), index) {
                self.drag = Some(((spot.0 - place.0, spot.1 - place.1), place));
            }
            return;
        }
        self.select(None);
        if let (Some(next), Some((x, y))) = (&self.next, self.landing(document.map(), spot)) {
            let mut thing = next.clone();
            (thing.x, thing.y) = (x as i16, y as i16);
            self.selected = document.add_thing(thing);
        }
    }

    /// What is placed next is of the kind of the chosen thing, which is the one
    /// that the list marks.
    fn follow_kind(&mut self, map: &Map, index: usize) {
        if let Some(thing) = map.things.get(index)
            && self
                .next
                .as_ref()
                .is_none_or(|next| next.spec.kind != thing.spec.kind)
        {
            self.next = Some(Thing::new(thing.spec.kind.as_str(), 0, 0));
        }
    }

    /// Where a click at `spot` places a thing, if that is in the level.
    pub fn landing(&self, map: &Map, spot: Spot) -> Option<Spot> {
        (inside(map, spot) == spot).then(|| snapped(map, spot))
    }

    /// The pointer moved to `spot` with the button down.
    pub fn drag_to(&mut self, map: &Map, spot: Spot) {
        if let Some((grab, to)) = &mut self.drag {
            // A click is not quite still, and moves nothing.
            let place = self.selected.and_then(|index| map.things.get(index));
            let Some((x, y)) = place.map(|thing| (i32::from(thing.x), i32::from(thing.y))) else {
                return;
            };
            let moved = (spot.0 - grab.0 - x, spot.1 - grab.1 - y);
            let half = i32::from(map.snap) / 2;
            if moved.0.abs().max(moved.1.abs()) <= half {
                *to = (x, y);
                return;
            }
            // Onto the middle of the grid's cells, so that a thing goes where
            // most of it is.
            let wanted = (spot.0 - grab.0 + half, spot.1 - grab.1 + half);
            *to = snapped(map, inside(map, wanted));
        }
    }

    /// The button came up: a thing that moved is put down, as part of the same
    /// step as its moves just before.
    pub fn release(&mut self, document: &mut Document) {
        let Some((_, (x, y))) = self.drag.take() else {
            return;
        };
        if let Some(index) = self.selected(document.map()) {
            self.settle(document);
            document.move_thing(index, x as i16, y as i16);
        }
    }

    /// Takes the kind and the values of a thing for the next one.
    pub fn pick(&mut self, map: &Map, index: usize) {
        self.next = map.things.get(index).map(Thing::copy);
        self.select(Some(index));
    }

    /// Takes the chosen thing away.
    pub fn remove(&mut self, document: &mut Document) {
        if let Some(index) = self.selected(document.map()) {
            self.select(None);
            document.remove_thing(index);
        }
    }

    /// Tells `document` before a change of the chosen thing whether it was
    /// chosen anew, which makes the change a step of its own.
    pub fn settle(&mut self, document: &mut Document) {
        if std::mem::take(&mut self.chosen_anew) {
            document.end_run();
        }
    }

    /// Moves the chosen thing by cells of the snap grid.
    pub fn nudge(&mut self, document: &mut Document, dx: i32, dy: i32) {
        let map = document.map();
        let Some((index, (x, y))) = self
            .selected(map)
            .and_then(|index| Some((index, self.place(map, index)?)))
        else {
            return;
        };
        let snap = i32::from(map.snap);
        let (x, y) = inside(map, (x + dx * snap, y + dy * snap));
        self.settle(document);
        document.move_thing(index, x as i16, y as i16);
    }
}

/// The nearest pixel of the level where a thing can be.
fn inside(map: &Map, spot: Spot) -> Spot {
    let last = |side: u16| (i32::from(side) * i32::from(map.block) - 1).min(MAX_PLACE.into());
    (
        spot.0.clamp(0, last(map.width)),
        spot.1.clamp(0, last(map.height)),
    )
}

/// The corner of the cell of the snap grid that `spot` is in.
fn snapped(map: &Map, (x, y): Spot) -> Spot {
    let snap = i32::from(map.snap.max(1));
    (x - x.rem_euclid(snap), y - y.rem_euclid(snap))
}
