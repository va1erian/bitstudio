//! The tools in use: what is chosen, what is placed next, and how the pointer changes them.

use std::cmp::Ordering;

use rivet_assets::ThingSpec;
use rivet_space::Level;
use rivet_space::level::{MAX_PLACE, PARTS, Piece, Place, What};

use super::ray::Ray;
use super::scene::Body;
use super::{Spot, difference, place, spot, sum};
use crate::history::Document;

/// The tools of the level editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Choose what is there, move and change it.
    #[default]
    Choose,
    /// Put more of something there.
    Place,
    /// Change the light, the fog and the backdrop.
    Light,
}

impl Tool {
    /// Every tool, in toolbar order.
    pub const ALL: [Tool; 3] = [Tool::Choose, Tool::Place, Tool::Light];

    /// The name shown on the toolbar.
    pub fn label(self) -> &'static str {
        match self {
            Tool::Choose => "Choose",
            Tool::Place => "Place",
            Tool::Light => "Light and fog",
        }
    }
}

/// The distances between the places that things snap to, in [`PARTS`]. With 0 they go where
/// they are put.
pub const SNAPS: [i32; 5] = [2 * PARTS, PARTS, PARTS / 2, PARTS / 4, 0];

/// How far something moves with a key when it does not snap.
const STEP: i32 = PARTS / 10;

/// How far away something can be put, in units.
const FAR: f64 = 200.0;

/// Something that can be put in a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stock {
    /// A mesh.
    Mesh {
        /// Its file.
        path: String,
        /// How it is put there. Which mesh of the level it is becomes known only then.
        piece: Piece,
    },
    /// A thing of the code.
    Thing(ThingSpec),
}

/// What a click puts in the level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Next {
    /// What it is.
    pub stock: Stock,
    /// How high over what is below it, in [`PARTS`].
    pub lift: i32,
}

/// What the pointer holds.
#[derive(Clone, Copy, Debug)]
struct Drag {
    /// What becomes chosen if the pointer does not move.
    other: usize,
    /// How high it is held, which stays the same.
    high: f64,
    /// From there to the place of what is held.
    hold: Spot,
}

/// A document with the tool, and what is chosen.
#[derive(Debug)]
pub struct Editor {
    /// The level and its history.
    pub document: Document<Level>,
    /// The tool that the primary button uses.
    pub tool: Tool,
    /// One of [`SNAPS`].
    pub snap: i32,
    /// What a click puts there.
    pub next: Option<Next>,
    selected: Option<usize>,
    drag: Option<Drag>,
}

impl Editor {
    /// An editor with nothing chosen.
    pub fn new(level: Level) -> Editor {
        Editor {
            document: Document::new(level),
            tool: Tool::default(),
            snap: PARTS / 2,
            next: None,
            selected: None,
            drag: None,
        }
    }

    /// Edits another level from now on.
    pub fn adopt(&mut self, level: Level) {
        let chosen = self
            .selected()
            .and_then(|n| self.document.now().placed.get(n));
        let same = |chosen: &_| level.placed.iter().position(|line| line.what == *chosen);
        let kept = chosen.and_then(|line| same(&line.what));
        self.document = Document::new(level);
        self.select(kept);
    }

    /// What is chosen, by its position in the level.
    pub fn selected(&self) -> Option<usize> {
        let there = self.document.now().placed.len();
        self.selected.filter(|index| *index < there)
    }

    /// Chooses something, or nothing.
    pub fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        self.drag = None;
        self.document.end_run();
    }

    /// Whether the pointer holds something.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The button went down on what `ray` meets: the nearest is chosen and held. What is
    /// chosen already stays so, that it can be moved though it is behind something else.
    pub fn press(&mut self, ray: &Ray, bodies: &[Body<'_>]) {
        let hits = hits(ray, bodies);
        let known = hits
            .iter()
            .position(|(index, _)| Some(*index) == self.selected);
        let Some((index, far)) = hits.get(known.unwrap_or(0)).copied() else {
            self.select(None);
            return;
        };
        self.select(Some(index));
        let held = ray.at(far);
        self.drag = Some(Drag {
            other: known.map_or(index, |at| hits[(at + 1) % hits.len()].0),
            high: held[1],
            hold: difference(bodies[index].at, held),
        });
    }

    /// The pointer moved with the button down: what it holds follows, as high as it was.
    pub fn drag_to(&mut self, ray: &Ray) {
        let (Some(drag), Some(index)) = (&mut self.drag, self.selected) else {
            return;
        };
        drag.other = index;
        let Some(there) = reachable(ray, ray.level(drag.high)) else {
            return;
        };
        let to = snapped(place(sum(there, drag.hold)), self.snap);
        self.move_to(index, |at| [to[0], at[1], to[2]]);
    }

    /// The button came up. If the pointer did not move, the next thing behind is chosen.
    pub fn release(&mut self) {
        if let Some(drag) = self.drag.take()
            && self.selected != Some(drag.other)
        {
            self.select(Some(drag.other));
        }
        self.document.end_run();
    }

    /// Lets go of what the pointer holds without a click: what is chosen stays so.
    pub fn let_go(&mut self) {
        self.drag = None;
        self.document.end_run();
    }

    /// Takes the last step back, or does it again. What is chosen stays so, though lines above
    /// it come or go.
    pub fn step(&mut self, redo: bool) {
        self.let_go();
        let before = self.document.now().clone();
        match redo {
            true => self.document.redo(),
            false => self.document.undo(),
        }
        let after = self.document.now();
        self.selected = self
            .selected
            .and_then(|index| after_step(&before, after, index));
    }

    /// Where a click puts the next thing.
    pub fn landing(&self, ray: &Ray, bodies: &[Body<'_>]) -> Option<Place> {
        let next = self.next.as_ref()?;
        let ground = bodies.iter().filter(|body| body.is_ground);
        let far = ground
            .filter_map(|body| body.meets(ray))
            .min_by(f64::total_cmp);
        let hit = reachable(ray, far.or_else(|| ray.level(0.0)))?;
        let [x, _, z] = snapped(place(hit), self.snap);
        let [right, _, away] = spot([x, 0, z]);
        // On a slope the ground may be higher there than where the pointer is.
        let floor = floor(bodies, [right, hit[1] + 0.5, away], None);
        let high = place([0.0, floor, 0.0])[1] + next.lift;
        Some([x, high.clamp(-MAX_PLACE, MAX_PLACE), z])
    }

    /// Puts the next thing at a place, or says why not.
    pub fn put(&mut self, at: Place) -> Result<(), String> {
        let Some(next) = self.next.clone() else {
            return Ok(());
        };
        let (what, path) = match next.stock {
            Stock::Mesh { path, piece } => (What::Piece(piece), Some(path)),
            Stock::Thing(spec) => (What::Thing(spec), None),
        };
        if !self.document.now().has_room_for(&what) {
            return Err("The level is full: it has 512 of them".into());
        }
        self.document.change(None, |level| {
            let what = match (what, path) {
                (What::Piece(piece), Some(path)) => {
                    let mesh = level.mesh_of(&path);
                    What::Piece(Piece { mesh, ..piece })
                }
                (what, _) => what,
            };
            level.place(what, at);
        });
        Ok(())
    }

    /// Makes the next thing one like that at `index`, as high over the ground.
    pub fn pick(&mut self, index: usize, bodies: &[Body<'_>]) {
        let level = self.document.now();
        let Some(line) = level.placed.get(index) else {
            return;
        };
        let stock = match &line.what.what {
            What::Thing(spec) => Stock::Thing(spec.clone()),
            What::Piece(piece) => {
                let Some(file) = level.meshes.get(piece.mesh) else {
                    return;
                };
                let (path, piece) = (file.what.path.clone(), piece.clone());
                Stock::Mesh { path, piece }
            }
        };
        let [x, high, z] = spot(line.what.at);
        let floor = floor(bodies, [x, high + 0.01, z], Some(index));
        let lift = place([0.0, high - floor, 0.0])[1];
        self.next = Some(Next { stock, lift });
        self.select(None);
        self.tool = Tool::Place;
    }

    /// Takes away what is chosen.
    pub fn remove(&mut self) {
        if let Some(index) = self.selected() {
            self.select(None);
            self.document.change(None, |level| level.remove(index));
        }
    }

    /// Moves what is chosen by so many steps to the right, up and away.
    pub fn nudge(&mut self, steps: [i32; 3]) {
        let step = if self.snap == 0 { STEP } else { self.snap };
        if let Some(index) = self.selected() {
            self.move_to(index, |at| {
                [0, 1, 2].map(|axis| at[axis].saturating_add(steps[axis] * step))
            });
        } else if self.tool == Tool::Place
            && let Some(next) = &mut self.next
        {
            next.lift = (next.lift + steps[1] * step).clamp(-MAX_PLACE, MAX_PLACE);
        }
    }

    /// Moves something. All moves of it in a row are one step.
    pub fn move_to(&mut self, index: usize, to: impl FnOnce(Place) -> Place) {
        let run = format!("move {index}");
        self.document.change(Some(&run), |level| {
            if let Some(line) = level.placed.get_mut(index) {
                line.what.at = to(line.what.at).map(|part| part.clamp(-MAX_PLACE, MAX_PLACE));
            }
        });
    }

    /// The mesh in the fields: the next one, or the chosen one. With it is its file.
    pub fn piece(&self) -> Option<(&str, &Piece)> {
        if self.tool == Tool::Place {
            return match &self.next.as_ref()?.stock {
                Stock::Mesh { path, piece } => Some((path, piece)),
                Stock::Thing(_) => None,
            };
        }
        let level = self.document.now();
        match &level.placed.get(self.selected()?)?.what.what {
            What::Piece(piece) => Some((&level.meshes.get(piece.mesh)?.what.path, piece)),
            What::Thing(_) => None,
        }
    }

    /// The thing in the fields: the next one, or the chosen one.
    pub fn spec(&self) -> Option<&ThingSpec> {
        if self.tool == Tool::Place {
            return match &self.next.as_ref()?.stock {
                Stock::Thing(spec) => Some(spec),
                Stock::Mesh { .. } => None,
            };
        }
        let level = self.document.now();
        match &level.placed.get(self.selected()?)?.what.what {
            What::Thing(spec) => Some(spec),
            What::Piece(_) => None,
        }
    }

    /// Changes the mesh in the fields. Changes of the same `field` in a row are one step.
    pub fn change_piece(&mut self, field: &str, change: impl FnOnce(&mut Piece)) {
        self.change_target(field, |what| {
            if let Target::Piece(piece) = what {
                change(piece);
            }
        });
    }

    /// The same for the thing in the fields.
    pub fn change_spec(&mut self, field: &str, change: impl FnOnce(&mut ThingSpec)) {
        self.change_target(field, |what| {
            if let Target::Thing(spec) = what {
                change(spec);
            }
        });
    }

    fn change_target(&mut self, field: &str, change: impl FnOnce(Target<'_>)) {
        if self.tool == Tool::Place {
            match self.next.as_mut().map(|next| &mut next.stock) {
                Some(Stock::Mesh { piece, .. }) => change(Target::Piece(piece)),
                Some(Stock::Thing(spec)) => change(Target::Thing(spec)),
                None => {}
            }
        } else if let Some(index) = self.selected() {
            let run = format!("{field} {index}");
            self.document.change(Some(&run), |level| {
                match level.placed.get_mut(index).map(|line| &mut line.what.what) {
                    Some(What::Piece(piece)) => change(Target::Piece(piece)),
                    Some(What::Thing(spec)) => change(Target::Thing(spec)),
                    None => {}
                }
            });
        }
    }
}

/// What the fields change.
enum Target<'a> {
    Piece(&'a mut Piece),
    Thing(&'a mut ThingSpec),
}

/// Where what was at `index` is after a step, with which one thing at most came or went.
fn after_step(before: &Level, after: &Level, index: usize) -> Option<usize> {
    let (was, is) = (before.placed.len(), after.placed.len());
    let is_same = |n: &usize| content(before, *n) == content(after, *n);
    let first = (0..was.min(is)).take_while(is_same).count();
    match was.cmp(&is) {
        _ if index < first => Some(index),
        Ordering::Equal => Some(index),
        Ordering::Less => Some(index + 1),
        Ordering::Greater => (index > first).then(|| index - 1),
    }
}

/// What is at `index`. A mesh goes by its file, as its number changes when others come and go.
fn content(level: &Level, index: usize) -> Option<(Place, Stock)> {
    let line = &level.placed.get(index)?.what;
    let stock = match &line.what {
        What::Thing(spec) => Stock::Thing(spec.clone()),
        What::Piece(piece) => Stock::Mesh {
            path: level.meshes.get(piece.mesh)?.what.path.clone(),
            piece: Piece {
                mesh: 0,
                ..piece.clone()
            },
        },
    };
    Some((line.at, stock))
}

/// All that a ray meets, and how far away: the nearest first, but what the game does not show
/// last, as it is often around something that one sees.
pub fn hits(ray: &Ray, bodies: &[Body<'_>]) -> Vec<(usize, f64)> {
    let met = bodies.iter().enumerate();
    let mut met: Vec<_> = met
        .filter_map(|(n, body)| Some((n, body.meets(ray)?)))
        .collect();
    met.sort_by(|(a, near), (b, far)| {
        let hidden = |index: usize| bodies[index].is_hidden;
        hidden(*a).cmp(&hidden(*b)).then(near.total_cmp(far))
    });
    met
}

/// How high the ground is below a place, but for that of the body `without`.
fn floor(bodies: &[Body<'_>], from: Spot, without: Option<usize>) -> f64 {
    let ground = bodies.iter().enumerate();
    let ground = ground.filter(|(n, body)| body.is_ground && Some(*n) != without);
    let below = ground.filter_map(|(_, body)| body.meets(&Ray::down(from)));
    below
        .min_by(f64::total_cmp)
        .map_or(0.0, |far| from[1] - far)
}

/// The place so far along a ray, unless it is too far away to be meant.
fn reachable(ray: &Ray, far: Option<f64>) -> Option<Spot> {
    let there = ray.at(far?);
    let [x, _, z] = difference(there, ray.from);
    (x.hypot(z) <= FAR).then_some(there)
}

/// The nearest place that things snap to, as high as it is.
fn snapped([x, high, z]: Place, snap: i32) -> Place {
    let near = |part: i32| match snap {
        0 => part,
        _ => (part + snap / 2).div_euclid(snap) * snap,
    };
    [near(x), high, near(z)]
}
