//! What makes other faces and points of those of a mesh. All that new faces have, their
//! colours and textures, comes from those they are made of.

mod cut;
mod extrude;
mod fill;
mod lay;
mod solid;

pub(super) use cut::{cut_between, cut_through};
pub(super) use extrude::{extrude_edges, extrude_faces};
pub(super) use fill::{fill, mirror};
pub(super) use lay::lay;
pub use solid::Solid;

use std::collections::HashMap;

use rivet_space::{Face, Mesh};

use super::{Numbers, Place, ways};
use crate::level::Spot;

/// The width and height of each texture, if it is known.
type Sizes = [Option<[u16; 2]>];

fn difference(a: Spot, b: Spot) -> Spot {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

fn sum(a: Spot, b: Spot) -> Spot {
    [0, 1, 2].map(|axis| a[axis] + b[axis])
}

fn dot(a: Spot, b: Spot) -> f64 {
    (0..3).map(|axis| a[axis] * b[axis]).sum()
}

fn cross(a: Spot, b: Spot) -> Spot {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The same way with a length of `long`, if it has any.
fn with_length(way: Spot, long: f64) -> Option<Spot> {
    let now = dot(way, way).sqrt();
    (now > 1e-9).then(|| way.map(|part| part / now * long))
}

/// The way that a face with these corners looks. It is as long as twice the face's area.
pub(super) fn normal(corners: &[Spot]) -> Spot {
    match corners {
        [a, b, c] => cross(difference(*b, *a), difference(*c, *a)),
        [a, b, c, d] => cross(difference(*c, *a), difference(*d, *b)),
        _ => [0.0; 3],
    }
}

/// A place in parts of a unit, moved by some of them.
fn moved(place: Place, way: Spot) -> Place {
    super::nearest(sum(place.map(f64::from), way))
}

/// `faces` in groups of those that hang together at their edges, as long as `is_one` says so
/// of the two.
fn islands(mesh: &Mesh, faces: &Numbers, is_one: impl Fn(usize, usize) -> bool) -> Vec<Numbers> {
    let mut at_edge: HashMap<_, Vec<usize>> = HashMap::new();
    for face in faces {
        for way in ways(&mesh.faces[*face]) {
            let there = at_edge.entry(super::chosen::edge(way)).or_default();
            there.push(*face);
        }
    }
    let mut left = faces.clone();
    let mut islands = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut island = Numbers::from([first]);
        let mut next = vec![first];
        while let Some(face) = next.pop() {
            for way in ways(&mesh.faces[face]) {
                for other in &at_edge[&super::chosen::edge(way)] {
                    if left.contains(other) && is_one(face, *other) {
                        left.remove(other);
                        island.insert(*other);
                        next.push(*other);
                    }
                }
            }
        }
        islands.push(island);
    }
    islands
}

/// Lets a face look the other way. Its first corner stays: a face of four is cut in two between
/// its second and its last, and so along the same line as before.
pub(super) fn turn_over(face: &mut Face) {
    face.corners[1..].reverse();
}

/// The way that a face of a mesh looks.
pub(super) fn looks(mesh: &Mesh, face: usize) -> Spot {
    normal(&super::corners(mesh, &mesh.faces[face]))
}
