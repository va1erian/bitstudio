//! A map with its history: every change is one undoable step.

use std::collections::{BTreeMap, VecDeque};

use rivet_assets::{MAX_THINGS, Map, Thing};

use super::Cell;

/// The most steps kept for undo.
const MAX_STEPS: usize = 100;

/// One change.
#[derive(Debug)]
enum Step {
    /// Cells painted: index, the tile before and the tile after.
    Cells(Vec<(usize, u16, u16)>),
    /// The whole map replaced (a resize, another tile set or margin).
    Replace(Box<(Map, Map)>),
    /// Things placed, moved, changed or taken away.
    Things(ThingsStep),
}

/// All things before and after a change.
#[derive(Debug)]
struct ThingsStep {
    before: Vec<Thing>,
    after: Vec<Thing>,
}

/// A kind of change that comes in many small ones, which are one step.
#[derive(Debug, PartialEq, Eq)]
enum Run {
    /// Letters typed in this field.
    Typing(String),
    /// Moves by the arrow keys.
    Moving,
}

/// A map being edited.
#[derive(Debug)]
pub struct Document {
    map: Map,
    saved: Map,
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    /// The thing and what is being done to it, while the last step is that and
    /// more of the same joins it.
    run: Option<(usize, Run)>,
    /// The tiles the open stroke has changed, as they were before it.
    stroke: BTreeMap<usize, u16>,
}

impl Document {
    /// A document that matches its file.
    pub fn new(map: Map) -> Document {
        Document {
            saved: map.clone(),
            map,
            undo: VecDeque::new(),
            redo: Vec::new(),
            run: None,
            stroke: BTreeMap::new(),
        }
    }

    /// The map as it is now.
    pub fn map(&self) -> &Map {
        &self.map
    }

    /// Whether the map differs from the one last saved.
    pub fn is_dirty(&self) -> bool {
        self.map != self.saved
    }

    /// Records that the map is now in its file.
    pub fn mark_saved(&mut self) {
        self.saved = self.map.clone();
        self.end_run();
    }

    /// Makes the next change a step of its own, even if it goes on with the
    /// last one.
    pub fn end_run(&mut self) {
        self.run = None;
    }

    /// Whether there is a step to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || !self.stroke.is_empty()
    }

    /// Whether there is a step to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// The tile at `cell`, or `None` outside the map.
    pub fn get(&self, cell: Cell) -> Option<u16> {
        self.map.cells.get(self.index(cell)?).copied()
    }

    /// Paints one cell as part of the current stroke. Cells outside the map are
    /// ignored.
    pub fn paint(&mut self, cell: Cell, tile: u16) {
        let Some(index) = self.index(cell) else {
            return;
        };
        let Some(slot) = self.map.cells.get_mut(index) else {
            return;
        };
        if *slot != tile {
            self.stroke.entry(index).or_insert(*slot);
            *slot = tile;
        }
    }

    /// Ends the current stroke, making it one undo step.
    pub fn end_stroke(&mut self) {
        let cells: Vec<_> = std::mem::take(&mut self.stroke)
            .into_iter()
            .filter_map(|(index, before)| {
                let after = *self.map.cells.get(index)?;
                (after != before).then_some((index, before, after))
            })
            .collect();
        if !cells.is_empty() {
            self.push(Step::Cells(cells));
        }
    }

    /// Changes the size, keeping what fits from the top left. Sides are brought
    /// into what a map can have.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.replace(self.map.resized(width, height));
    }

    /// Names the tile set the map is drawn with.
    pub fn set_tiles(&mut self, path: Option<String>) {
        self.change(|map| map.tiles = path);
    }

    /// Changes something of the map as a whole, as one step.
    pub fn change(&mut self, change: impl FnOnce(&mut Map)) {
        let mut next = self.map.clone();
        change(&mut next);
        self.replace(next);
    }

    /// Places `thing`, and says at which position it is. `None` when the level
    /// is full.
    pub fn add_thing(&mut self, thing: Thing) -> Option<usize> {
        let index = self.map.things.len();
        if index >= MAX_THINGS {
            return None;
        }
        self.change_things(None, |things| things.push(thing));
        Some(index)
    }

    /// Takes the thing at `index` away.
    pub fn remove_thing(&mut self, index: usize) {
        if index < self.map.things.len() {
            self.change_things(None, |things| drop(things.remove(index)));
        }
    }

    /// Changes the thing at `index`. Changes in a row to the same `field` of it
    /// are one step, so that typing is not undone letter by letter.
    pub fn edit_thing(
        &mut self,
        index: usize,
        field: Option<&str>,
        change: impl FnOnce(&mut Thing),
    ) {
        let run = field.map(|field| (index, Run::Typing(field.to_string())));
        self.change_things(run, |things| {
            if let Some(thing) = things.get_mut(index) {
                change(thing);
            }
        });
    }

    /// Puts the thing at `index` at `x`, `y`. Moves of it in a row are one
    /// step, by drag or arrow key, so that placing something with care does
    /// not use up the history.
    pub fn move_thing(&mut self, index: usize, x: i16, y: i16) {
        self.change_things(Some((index, Run::Moving)), |things| {
            if let Some(thing) = things.get_mut(index) {
                (thing.x, thing.y) = (x, y);
            }
        });
    }

    fn change_things(&mut self, run: Option<(usize, Run)>, change: impl FnOnce(&mut Vec<Thing>)) {
        self.end_stroke();
        let before = self.map.things.clone();
        change(&mut self.map.things);
        if self.map.things == before {
            return;
        }
        let after = self.map.things.clone();
        if run.is_some()
            && run == self.run
            && let Some(Step::Things(last)) = self.undo.back_mut()
        {
            last.after = after;
            self.redo.clear();
            // Back where it began, there is nothing left to undo.
            if last.before == last.after {
                self.undo.pop_back();
                self.end_run();
            }
            return;
        }
        self.push(Step::Things(ThingsStep { before, after }));
        self.run = run;
    }

    fn replace(&mut self, next: Map) {
        self.end_stroke();
        if next != self.map {
            let before = std::mem::replace(&mut self.map, next.clone());
            self.push(Step::Replace(Box::new((before, next))));
        }
    }

    /// Takes the last step back.
    pub fn undo(&mut self) {
        self.end_stroke();
        self.end_run();
        if let Some(step) = self.undo.pop_back() {
            match &step {
                Step::Cells(cells) => {
                    for &(index, before, _) in cells {
                        if let Some(slot) = self.map.cells.get_mut(index) {
                            *slot = before;
                        }
                    }
                }
                Step::Replace(maps) => self.map = maps.0.clone(),
                Step::Things(step) => self.map.things = step.before.clone(),
            }
            self.redo.push(step);
        }
    }

    /// Does the last undone step again.
    pub fn redo(&mut self) {
        self.end_stroke();
        self.end_run();
        if let Some(step) = self.redo.pop() {
            match &step {
                Step::Cells(cells) => {
                    for &(index, _, after) in cells {
                        if let Some(slot) = self.map.cells.get_mut(index) {
                            *slot = after;
                        }
                    }
                }
                Step::Replace(maps) => self.map = maps.1.clone(),
                Step::Things(step) => self.map.things = step.after.clone(),
            }
            self.undo.push_back(step);
        }
    }

    fn push(&mut self, step: Step) {
        self.end_run();
        self.redo.clear();
        self.undo.push_back(step);
        if self.undo.len() > MAX_STEPS {
            self.undo.pop_front();
        }
    }

    fn index(&self, (x, y): Cell) -> Option<usize> {
        let x = u16::try_from(x).ok().filter(|&x| x < self.map.width)?;
        let y = u16::try_from(y).ok().filter(|&y| y < self.map.height)?;
        Some(usize::from(y) * usize::from(self.map.width) + usize::from(x))
    }
}
