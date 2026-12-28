//! The level editor's model: no widgets, no windows.

mod budget;
mod document;
mod editor;
mod eye;
mod looks;
mod ray;
mod scene;
#[cfg(test)]
mod tests;

pub use budget::{Budget, Lamps};
pub use document::Document;
pub use editor::{Editor, Next, SNAPS, Stock, Tool, hits};
pub use eye::{Eye, View, angles, direction};
pub use looks::Looks;
pub use ray::Ray;
pub(crate) use scene::MOST_CLOSER;
pub use scene::{Body, Shot};

use rivet_space::level::{PARTS, Place};

/// A place in units: `x` to the right, `y` up and `z` away.
pub type Spot = [f64; 3];

/// Where a place of a file is.
pub fn spot(place: Place) -> Spot {
    place.map(|part| f64::from(part) / f64::from(PARTS))
}

/// The nearest place that a file can have.
pub fn place(spot: Spot) -> Place {
    use rivet_space::level::MAX_PLACE;
    spot.map(|part| ((part * f64::from(PARTS)).round() as i32).clamp(-MAX_PLACE, MAX_PLACE))
}

fn sum(a: Spot, b: Spot) -> Spot {
    [0, 1, 2].map(|axis| a[axis] + b[axis])
}

fn difference(a: Spot, b: Spot) -> Spot {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

fn times(a: Spot, by: f64) -> Spot {
    a.map(|part| part * by)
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
