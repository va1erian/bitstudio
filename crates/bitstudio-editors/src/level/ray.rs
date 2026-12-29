//! What is under the pointer: a ray, and where it meets a mesh.

use rivet_mir::space::{Mesh, UNIT};

use super::{Spot, cross, difference, dot, sum, times};

/// How far beside a triangle a ray still meets it, for a side of 1. Rounding must not let one go
/// through between two that lie beside each other.
const CRACK: f64 = 1e-9;

/// The triangles of a face, as the machines cut one of four corners in two.
pub(crate) fn halves(corners: &[Spot]) -> Vec<[Spot; 3]> {
    match *corners {
        [a, b, c] => vec![[a, b, c]],
        [a, b, c, d] => vec![[a, b, d], [b, c, d]],
        _ => Vec::new(),
    }
}

/// A way through the level from one place on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Where it begins.
    pub from: Spot,
    /// Where it goes, of any length. That is the measure of how far something is along it.
    pub way: Spot,
}

impl Ray {
    /// Straight down from a place.
    pub fn down(from: Spot) -> Ray {
        let way = [0.0, -1.0, 0.0];
        Ray { from, way }
    }

    /// The place so far along it.
    pub fn at(&self, far: f64) -> Spot {
        sum(self.from, times(self.way, far))
    }

    /// How far it is to the plane of all places so high.
    pub fn level(&self, high: f64) -> Option<f64> {
        let far = (high - self.from[1]) / self.way[1];
        (far.is_finite() && far > 0.0).then_some(far)
    }

    /// How far it is to the first face of a mesh that looks towards where it comes from. The
    /// ray is in the units of the mesh.
    pub(super) fn meets(&self, mesh: &Mesh) -> Option<f64> {
        let point = |corner: usize| {
            let point = mesh.points.get(corner)?;
            Some(point.map(|part| f64::from(part) / f64::from(UNIT)))
        };
        let mut nearest: Option<f64> = None;
        for face in &mesh.faces {
            let corners = face.corners.iter().map(|c| point(c.point.into()));
            let Some(corners) = corners.collect::<Option<Vec<Spot>>>() else {
                continue;
            };
            let met = self.meets_face(&corners);
            nearest = met.into_iter().chain(nearest).min_by(f64::total_cmp);
        }
        nearest
    }

    /// How far it is to a face, if that looks towards where the ray comes from.
    pub(crate) fn meets_face(&self, corners: &[Spot]) -> Option<f64> {
        let met = halves(corners).into_iter();
        met.filter_map(|half| self.corner(half))
            .min_by(f64::total_cmp)
    }

    /// How far it is to a triangle whose corners go clockwise for whoever looks along it
    /// (Möller and Trumbore, *Fast, Minimum Storage Ray/Triangle Intersection*, 1997).
    fn corner(&self, [a, b, c]: [Spot; 3]) -> Option<f64> {
        let (right, down) = (difference(b, a), difference(c, a));
        let normal = cross(right, down);
        let facing = -dot(normal, self.way);
        if facing <= 1e-12 {
            return None;
        }
        let from = difference(self.from, a);
        let side = cross(from, self.way);
        let (u, v) = (dot(down, side) / facing, -dot(right, side) / facing);
        let far = dot(normal, from) / facing;
        let is_in = u >= -CRACK && v >= -CRACK && u + v <= 1.0 + CRACK;
        (is_in && far > 0.0).then_some(far)
    }
}
