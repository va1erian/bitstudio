//! A map with its history: every change is one undoable step.

use std::collections::{BTreeMap, VecDeque};

use rivet_assets::Map;

use super::Cell;

/// The most steps kept for undo.
const MAX_STEPS: usize = 100;

/// One change.
#[derive(Debug)]
enum Step {
    /// Cells painted: index, the tile before and the tile after.
    Cells(Vec<(usize, u16, u16)>),
    /// The whole map replaced (a resize, another tile set).
    Replace(Box<(Map, Map)>),
}

/// A map being edited.
#[derive(Debug)]
pub struct Document {
    map: Map,
    saved: Map,
    undo: VecDeque<Step>,
    redo: Vec<Step>,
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
    /// into 1..=256.
    pub fn resize(&mut self, width: u16, height: u16) {
        let mut next = Map::new(width, height);
        next.tiles = self.map.tiles.clone();
        next.notes = self.map.notes.resized(next.height);
        for y in 0..next.height.min(self.map.height) {
            for x in 0..next.width.min(self.map.width) {
                next.set(x, y, self.map.get(x, y).unwrap_or(Map::EMPTY));
            }
        }
        self.replace(next);
    }

    /// Names the tile set the map is drawn with.
    pub fn set_tiles(&mut self, path: Option<String>) {
        let mut next = self.map.clone();
        next.tiles = path;
        self.replace(next);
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
            }
            self.redo.push(step);
        }
    }

    /// Does the last undone step again.
    pub fn redo(&mut self) {
        self.end_stroke();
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
            }
            self.undo.push_back(step);
        }
    }

    fn push(&mut self, step: Step) {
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
