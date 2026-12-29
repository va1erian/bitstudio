//! What of a mesh is under the pointer, as a camera sees it.

use rivet_space::Mesh;

use super::chosen::{Edge, edges};
use super::shape::normal;
use super::{Chosen, Kind, One, corners, spot};
use crate::level::{Ray, Spot, View};

/// How much nearer something has to be to hide what is behind it, for each unit that this is
/// away. The faces at a point meet there, and hide nothing.
const NEARER: f64 = 0.002;

/// A mesh before a camera. Places on the picture are pixels of it.
pub struct Sight<'a> {
    mesh: &'a Mesh,
    view: View,
    /// Whether one sees through the faces.
    through: bool,
    /// Where the corners of each face are.
    faces: Vec<Vec<Spot>>,
}

impl<'a> Sight<'a> {
    /// `mesh` as `view` shows it. With `through`, one sees through the faces.
    pub fn new(mesh: &'a Mesh, view: View, through: bool) -> Sight<'a> {
        let faces = mesh.faces.iter().map(|face| corners(mesh, face)).collect();
        Sight {
            mesh,
            view,
            through,
            faces,
        }
    }

    fn at(&self, point: usize) -> Spot {
        spot(self.mesh.points[point].at)
    }

    /// Whether no face hides a place.
    fn is_seen(&self, there: Spot) -> bool {
        let from = self.view.eye.at;
        let way = [0, 1, 2].map(|axis| there[axis] - from[axis]);
        let ray = Ray { from, way };
        // The place is as far along the ray as that is long.
        let hides = |face: &Vec<Spot>| ray.meets_face(face).is_some_and(|far| far < 1.0 - NEARER);
        self.through || !self.faces.iter().any(hides)
    }

    /// The points that one sees, and where.
    pub fn points(&self) -> Vec<(usize, [f64; 2])> {
        let points = 0..self.mesh.points.len();
        let there = points.filter_map(|point| Some((point, self.view.pixel(self.at(point))?)));
        there
            .filter(|(point, _)| self.is_seen(self.at(*point)))
            .collect()
    }

    /// The edges that one sees at least the middle of.
    pub fn edges(&self) -> Vec<Edge> {
        let middle = |[a, b]: &Edge| {
            let (a, b) = (self.at(*a), self.at(*b));
            [0, 1, 2].map(|axis| (a[axis] + b[axis]) / 2.0)
        };
        let edges = edges(self.mesh).into_iter();
        edges.filter(|edge| self.is_seen(middle(edge))).collect()
    }

    /// The nearest one of a kind at a pixel, or no more than `reach` pixels from it, and the
    /// place on it there.
    pub fn pick(&self, kind: Kind, at: [f64; 2], reach: f64) -> Option<(One, Spot)> {
        match kind {
            Kind::Points => {
                let far = |(point, there): (usize, [f64; 2])| {
                    let spot = self.at(point);
                    ((One::Point(point), spot), away(at, there))
                };
                nearest(self.points().into_iter().map(far), reach)
            }
            Kind::Edges => {
                let edges = edges(self.mesh).into_iter();
                let there = edges.filter_map(|edge| {
                    let (far, there) = self.nearest_on(edge, at)?;
                    (far <= reach && self.is_seen(there)).then_some(((One::Edge(edge), there), far))
                });
                nearest(there, reach)
            }
            Kind::Faces => {
                let ray = self.view.ray(at);
                let faces = self.faces.iter().enumerate();
                let met = faces.filter_map(|(n, face)| {
                    let far = ray.meets_face(face)?;
                    Some(((One::Face(n), ray.at(far)), far))
                });
                nearest(met, f64::INFINITY)
            }
        }
    }

    /// How far an edge is from a pixel, and the place on it that is nearest there.
    fn nearest_on(&self, [a, b]: Edge, at: [f64; 2]) -> Option<(f64, Spot)> {
        // One that goes on behind the camera ends where it leaves the picture.
        let [a, b] = self.view.cut([self.at(a), self.at(b)])?;
        let [from, to] = self.view.line([a, b])?;
        let way = [to[0] - from[0], to[1] - from[1]];
        let long = way[0] * way[0] + way[1] * way[1];
        let along = (at[0] - from[0]) * way[0] + (at[1] - from[1]) * way[1];
        let part = if long > 0.0 { along / long } else { 0.0 }.clamp(0.0, 1.0);
        let pixel = [from[0] + way[0] * part, from[1] + way[1] * part];
        // What is farther away is shorter on the picture.
        let [near, far] = [a, b].map(|end| self.view.eye.seen(end)[2].max(f64::MIN_POSITIVE));
        let part = part * near / ((1.0 - part) * far + part * near);
        let there = [0, 1, 2].map(|axis| a[axis] + (b[axis] - a[axis]) * part);
        Some((away(at, pixel), there))
    }

    /// Those of a kind that are whole in a box on the picture.
    pub fn within(&self, kind: Kind, [a, b]: [[f64; 2]; 2]) -> Chosen {
        let is_in = |(_, at): &(usize, [f64; 2])| {
            (0..2).all(|axis| {
                let (low, high) = (a[axis].min(b[axis]), a[axis].max(b[axis]));
                (low..=high).contains(&at[axis])
            })
        };
        let points = self.points().into_iter().filter(is_in);
        let points = Chosen::Points(points.map(|(point, _)| point).collect());
        match points.turned(kind, self.mesh) {
            Chosen::Faces(faces) => {
                let faces = faces.into_iter().filter(|face| self.shows(*face));
                Chosen::Faces(faces.collect())
            }
            Chosen::Edges(some) => {
                let seen = self.edges();
                let some = some.into_iter().filter(|edge| seen.contains(edge));
                Chosen::Edges(some.collect())
            }
            points => points,
        }
    }

    /// Whether one sees a face, and that not from behind.
    fn shows(&self, face: usize) -> bool {
        let corners = &self.faces[face];
        // One of four may be bent. This is on the line where it is cut in two.
        let on_it = match corners[..] {
            [_, b, _, d] => vec![b, d],
            _ => corners.clone(),
        };
        let count = on_it.len() as f64;
        let middle = [0, 1, 2].map(|axis| on_it.iter().map(|at| at[axis]).sum::<f64>() / count);
        let look = normal(corners);
        let from = self.view.eye.at;
        let is_to_us = (0..3).map(|axis| (from[axis] - middle[axis]) * look[axis]);
        self.through || is_to_us.sum::<f64>() > 0.0 && self.is_seen(middle)
    }

    /// Where the corners of a face are.
    pub fn face(&self, face: usize) -> &[Spot] {
        &self.faces[face]
    }

    /// Where the ends of an edge are.
    pub fn ends(&self, edge: Edge) -> [Spot; 2] {
        edge.map(|point| self.at(point))
    }
}

/// How far two pixels are from each other.
fn away(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The one that is least far away, of those no farther than `reach`.
fn nearest<T>(some: impl Iterator<Item = (T, f64)>, reach: f64) -> Option<T> {
    let near = some.filter(|(_, far)| *far <= reach);
    let nearest = near.min_by(|(_, a), (_, b)| a.total_cmp(b));
    nearest.map(|(one, _)| one)
}
