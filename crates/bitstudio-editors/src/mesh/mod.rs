//! The mesh editor's model: no widgets, no windows.

mod chosen;
mod editor;
mod look;
mod shape;
mod sheet;
mod sight;
mod steps;
#[cfg(test)]
mod tests;

pub use chosen::{Chosen, Edge, Kind, One, edge_after};
pub use editor::{Editor, SNAPS};
pub use look::{Look, look};
pub use shape::Solid;
pub use sight::Sight;

use std::collections::BTreeSet;

use rivet_mir::space::UNIT;
use rivet_space::{Face, Mesh};

use crate::level::Spot;

/// Which of a mesh's points or faces.
pub type Numbers = BTreeSet<usize>;

/// Where a point is, in parts of a [`UNIT`].
pub type Place = [i16; 3];

/// Where a place of a mesh is in units.
pub fn spot(place: Place) -> Spot {
    place.map(|part| f64::from(part) / f64::from(UNIT))
}

/// How far from the middle a point can be: a file has as much to both sides.
const FAR: f64 = i16::MAX as f64;

/// The nearest place that a point can have, from one in parts.
fn nearest(parts: Spot) -> Place {
    parts.map(|part| part.round().clamp(-FAR, FAR) as i16)
}

/// The way from each corner of a face to the next.
fn ways(face: &Face) -> impl Iterator<Item = [usize; 2]> + '_ {
    let next = face.corners.iter().cycle().skip(1);
    let corners = face.corners.iter().zip(next);
    corners.map(|(from, to)| [from.point, to.point])
}

/// Where the corners of a face are.
fn corners(mesh: &Mesh, face: &Face) -> Vec<Spot> {
    let corners = face.corners.iter();
    corners
        .map(|corner| spot(mesh.points[corner.point].at))
        .collect()
}

/// The least and the most that places have on each axis.
pub(crate) fn bounds(places: impl Iterator<Item = Place>) -> Option<[Place; 2]> {
    places.fold(None, |ends, place| {
        let [low, high] = ends.unwrap_or([place; 2]);
        let both = |end: Place, pick: fn(i16, i16) -> i16| {
            [0, 1, 2].map(|axis| pick(end[axis], place[axis]))
        };
        Some([both(low, i16::min), both(high, i16::max)])
    })
}
