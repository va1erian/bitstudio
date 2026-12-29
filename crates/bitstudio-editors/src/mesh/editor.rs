//! What is chosen of a mesh, and how the pointer, the keys and the fields change it.

use std::collections::BTreeMap;

use rivet_mir::space::UNIT;
use rivet_space::{Draft, Mesh};

use super::sheet::SheetGrip;
use super::{Chosen, FAR, Kind, One, Place, bounds, nearest, spot};
use crate::history::Document;
use crate::level::{Eye, Ray, Spot};

/// The distances between the places that points snap to, in parts of a unit. With 0 they go
/// where they are put.
pub const SNAPS: [i16; 6] = [256, 128, 64, 32, 16, 0];

/// How far something moves with a key when it does not snap, in parts of a unit.
const STEP: i16 = 8;

/// What is held with the pointer.
struct Grip {
    /// Where the pointer took hold.
    at: Spot,
    /// The axis that it does not go along: the one that most looks at the camera.
    away: usize,
    /// The point that snaps. The others keep their distance to it.
    leader: Place,
    /// Where the points were.
    points: BTreeMap<usize, Place>,
}

/// A mesh, and what of it is chosen.
pub struct Editor {
    /// The mesh with its history, and what of it the next step is about.
    pub document: Document<Draft, Chosen>,
    /// How far the places are from each other that points snap to, one of [`SNAPS`].
    pub snap: i16,
    /// The colour of what is new, and of what is painted.
    pub paint: [u8; 3],
    /// The width and height of the mesh's textures, as far as they can be read.
    pub sizes: Vec<Option<[u16; 2]>>,
    grip: Option<Grip>,
    pub(super) sheet_grip: Option<SheetGrip>,
}

impl Editor {
    /// An editor of `draft`.
    pub fn new(draft: Draft) -> Editor {
        Editor {
            document: Document::new(draft),
            snap: 64,
            paint: [0xC0; 3],
            sizes: Vec::new(),
            grip: None,
            sheet_grip: None,
        }
    }

    /// Edits another mesh from now on, without a way back to this one.
    pub fn adopt(&mut self, draft: Draft) {
        self.let_go();
        let chosen = self.chosen().followed(self.mesh(), draft.mesh());
        self.document = Document::new(draft);
        self.document.choose(chosen);
    }

    /// The mesh as it is now.
    pub fn mesh(&self) -> &Mesh {
        self.document.now().mesh()
    }

    /// What of it is chosen.
    pub fn chosen(&self) -> &Chosen {
        self.document.chosen()
    }

    /// Lets a click choose this kind. What is chosen is so as that kind.
    pub fn set_kind(&mut self, kind: Kind) {
        self.let_go();
        let chosen = self.chosen().turned(kind, self.mesh());
        self.document.choose(chosen);
    }

    /// Chooses what is under the pointer, or nothing. With `more`, it is chosen or no longer
    /// chosen beside the others.
    pub fn choose(&mut self, one: Option<One>, more: bool) {
        let mut chosen = self.begun(more);
        if let Some(one) = one {
            chosen.switch(one);
        }
        self.document.choose(chosen);
    }

    /// Chooses all of these, with `more` beside what is chosen already.
    pub fn choose_all(&mut self, there: Chosen, more: bool) {
        let mut chosen = self.begun(more);
        chosen.add(there);
        self.document.choose(chosen);
    }

    /// What is chosen, or with `more` false nothing.
    fn begun(&self, more: bool) -> Chosen {
        match more {
            true => self.chosen().clone(),
            false => Chosen::none(self.chosen().kind()),
        }
    }

    /// Takes hold of what is chosen at a place of it, or at what the pointer has beside that, to
    /// drag it.
    pub fn hold(&mut self, at: Spot, ray: &Ray, eye: &Eye) {
        let away = axes(eye)[2].0;
        let Some(at) = across(ray, at, away) else {
            return;
        };
        self.document.end_run();
        let mesh = self.mesh();
        let points = self.chosen().points(mesh).into_iter();
        let points: BTreeMap<_, _> = points.map(|n| (n, mesh.points[n].at)).collect();
        let far = |place: &&Place| {
            let place = spot(**place);
            (0..3).map(|axis| (place[axis] - at[axis]).powi(2)).sum()
        };
        let leader = points
            .values()
            .min_by(|a, b| f64::total_cmp(&far(a), &far(b)));
        let Some(&leader) = leader else { return };
        self.grip = Some(Grip {
            at,
            away,
            leader,
            points,
        });
    }

    /// Whether something is held, on the mesh or on its texture.
    pub fn is_holding(&self) -> bool {
        self.grip.is_some() || self.sheet_grip.is_some()
    }

    /// Moves what is held to where the pointer is.
    pub fn drag_to(&mut self, ray: &Ray) {
        let Some(grip) = &self.grip else { return };
        let axis = grip.away;
        let Some(there) = across(ray, grip.at, axis) else {
            return;
        };
        let way = [0, 1, 2].map(|part| {
            let way = (there[part] - grip.at[part]) * f64::from(UNIT);
            let from = f64::from(grip.leader[part]);
            if part == axis {
                0.0
            } else {
                snapped(from + way, self.snap) - from
            }
        });
        let points = grip.points.clone();
        self.shift(Some("drag"), &points, way);
    }

    /// Lets go of what is held.
    pub fn let_go(&mut self) {
        let is_held = self.grip.take().is_some();
        if self.sheet_grip.take().is_some() || is_held {
            self.document.end_run();
        }
    }

    /// Moves points from where they were, all by as much, and no farther than there are places.
    fn shift(&mut self, run: Option<&str>, points: &BTreeMap<usize, Place>, way: Spot) {
        let Some([low, high]) = bounds(points.values().copied()) else {
            return;
        };
        let way = [0, 1, 2]
            .map(|axis| way[axis].clamp(-FAR - f64::from(low[axis]), FAR - f64::from(high[axis])));
        self.document.change(run, |draft| {
            for (point, from) in points {
                let to = [0, 1, 2].map(|axis| f64::from(from[axis]) + way[axis]);
                draft.move_point(*point, nearest(to));
            }
        });
    }

    fn places(&self) -> BTreeMap<usize, Place> {
        let mesh = self.mesh();
        let points = self.chosen().points(mesh).into_iter();
        points.map(|n| (n, mesh.points[n].at)).collect()
    }

    /// Moves what is chosen by so many steps to the right, up and away, along the axes that
    /// most look there for the camera.
    pub fn nudge(&mut self, steps: [i32; 3], eye: &Eye) {
        let step = f64::from(if self.snap == 0 { STEP } else { self.snap });
        let mut way = [0.0; 3];
        for ((axis, sign), steps) in axes(eye).into_iter().zip(steps) {
            way[axis] = sign * f64::from(steps) * step;
        }
        let points = self.places();
        self.shift(Some("nudge"), &points, way);
    }

    /// The least and the most that what is chosen has on each axis.
    pub fn bounds(&self) -> Option<[Place; 2]> {
        bounds(self.places().into_values())
    }

    /// Moves what is chosen so that its middle is there on one axis, in parts of a unit.
    pub fn put_middle(&mut self, axis: usize, there: f64) {
        let Some([low, high]) = self.bounds() else {
            return;
        };
        let mut way = [0.0; 3];
        way[axis] = there - middle(low[axis], high[axis]);
        let points = self.places();
        self.shift(Some(&format!("middle {axis}")), &points, way);
    }

    /// Stretches what is chosen from its middle until it is so long on one axis, or as long as
    /// there are places. What is flat there stays so.
    pub fn stretch(&mut self, axis: usize, long: f64) {
        let Some([low, high]) = self.bounds() else {
            return;
        };
        let (middle, now) = (
            middle(low[axis], high[axis]),
            f64::from(high[axis]) - f64::from(low[axis]),
        );
        if now == 0.0 {
            return;
        }
        let long = long.min(2.0 * (FAR - middle.abs()));
        let points = self.places();
        let run = format!("long {axis}");
        self.document.change(Some(&run), |draft| {
            for (point, from) in points {
                let mut to = from.map(f64::from);
                to[axis] = middle + (to[axis] - middle) * long / now;
                draft.move_point(point, nearest(to));
            }
        });
    }

    /// Takes the last step back, or does it again.
    pub fn back(&mut self, redo: bool) {
        self.let_go();
        if redo {
            self.document.redo();
        } else {
            self.document.undo();
        }
    }
}

/// Where a ray goes through the plane that is upright on an axis at a place.
fn across(ray: &Ray, at: Spot, axis: usize) -> Option<Spot> {
    let far = (at[axis] - ray.from[axis]) / ray.way[axis];
    (far.is_finite() && far > 0.0).then(|| ray.at(far))
}

/// The middle between two parts.
pub(super) fn middle(low: i16, high: i16) -> f64 {
    (f64::from(low) + f64::from(high)) / 2.0
}

/// The nearest place on an axis that is a multiple of `snap`.
fn snapped(part: f64, snap: i16) -> f64 {
    match f64::from(snap) {
        0.0 => part.round(),
        snap => (part / snap).round() * snap,
    }
}

/// The axes that most look to the right, up and away for a camera, each once, and whether
/// they do so forwards or backwards.
fn axes(eye: &Eye) -> [(usize, f64); 3] {
    let turn = eye.turn();
    let most = |way: Spot, taken: &[usize]| {
        let there = turn.of(way);
        let free = (0..3).filter(|axis| !taken.contains(axis));
        let axis = free.max_by(|a, b| there[*a].abs().total_cmp(&there[*b].abs()));
        let axis = axis.unwrap_or_default();
        (axis, if there[axis] < 0.0 { -1.0 } else { 1.0 })
    };
    let away = most([0.0, 0.0, 1.0], &[]);
    let right = most([1.0, 0.0, 0.0], &[away.0]);
    let up = most([0.0, 1.0, 0.0], &[away.0, right.0]);
    [right, up, away]
}
