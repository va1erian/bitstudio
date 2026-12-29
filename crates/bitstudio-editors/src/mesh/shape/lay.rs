//! Laying faces on a texture.

use rivet_space::{Draft, Mesh};

use super::super::{Numbers, corners, spot};
use super::{islands, looks};
use crate::level::Spot;

/// A direction along an axis: which one, and whether it goes backwards there.
type Way = (usize, f64);

/// Lays faces on their texture as one sees them from their side, those that hang together as
/// one piece. Each piece is as large as it fits, or has as many pixels for each unit as `dense`
/// says if it fits then, and begins in the upper left corner.
pub(in super::super) fn lay(
    draft: &mut Draft,
    faces: &Numbers,
    size: [u16; 2],
    dense: Option<f64>,
) {
    let mesh = draft.mesh();
    let side = |face: usize| main_axis(looks(mesh, face));
    let pieces = islands(mesh, faces, |a, b| side(a) == side(b));
    let pieces: Vec<_> = pieces
        .into_iter()
        .map(|piece| {
            let first = piece.first().copied().unwrap_or_default();
            (sheet(side(first)), piece)
        })
        .collect();
    for (axes, piece) in pieces {
        lay_piece(draft, &piece, axes, size, dense);
    }
}

/// Which axis a way goes along most.
fn main_axis(way: Spot) -> Way {
    let axes = (0..3).max_by(|a, b| way[*a].abs().total_cmp(&way[*b].abs()));
    let axis = axes.unwrap_or_default();
    (axis, if way[axis] < 0.0 { -1.0 } else { 1.0 })
}

/// What is to the right and down on a face that looks along an axis, for whoever stands
/// before it. On one that lies flat, away is up.
fn sheet((axis, sign): Way) -> [Way; 2] {
    match axis {
        0 => [(2, sign), (1, -1.0)],
        1 => [(0, sign), (2, -1.0)],
        _ => [(0, -sign), (1, -1.0)],
    }
}

fn lay_piece(
    draft: &mut Draft,
    piece: &Numbers,
    axes: [Way; 2],
    size: [u16; 2],
    dense: Option<f64>,
) {
    let mesh = draft.mesh();
    let flat = |point: usize| {
        let at = spot(mesh.points[point].at);
        axes.map(|(axis, sign)| at[axis] * sign)
    };
    let there = piece.iter().map(|face| {
        let corners = mesh.faces[*face].corners.iter();
        let corners: Vec<_> = corners.map(|corner| flat(corner.point)).collect();
        (*face, corners)
    });
    let there: Vec<(usize, Vec<[f64; 2]>)> = there.collect();
    let all = || there.iter().flat_map(|(_, corners)| corners);
    let end = |axis: usize, pick: fn(f64, f64) -> f64| all().map(|at| at[axis]).reduce(pick);
    let (Some(left), Some(top)) = (end(0, f64::min), end(1, f64::min)) else {
        return;
    };
    let long = [0, 1].map(|axis| end(axis, f64::max).unwrap_or(0.0) - [left, top][axis]);
    let fits = [0, 1].map(|axis| f64::from(size[axis]) / long[axis]);
    // What has no width has room for any number.
    let most = fits.into_iter().fold(f64::INFINITY, f64::min);
    let dense = dense.map_or(most, |dense| dense.min(most));
    let dense = if dense.is_finite() { dense } else { 0.0 };
    for (face, corners) in there {
        for (corner, at) in draft.face_mut(face).corners.iter_mut().zip(corners) {
            let pixel = [0, 1].map(|axis| (at[axis] - [left, top][axis]) * dense);
            corner.place = [0, 1].map(|axis| (pixel[axis].round() as u16).min(size[axis]));
        }
    }
}

/// How many pixels of its texture a face has for each unit, by its area.
pub(super) fn pixels_per_unit(mesh: &Mesh, face: usize) -> Option<f64> {
    let face = &mesh.faces[face];
    face.texture?;
    let flat = |at: &rivet_space::Corner| [f64::from(at.place[0]), f64::from(at.place[1]), 0.0];
    let pixels: Vec<Spot> = face.corners.iter().map(flat).collect();
    let area = |corners: &[Spot]| {
        let way = super::normal(corners);
        super::dot(way, way).sqrt()
    };
    let dense = (area(&pixels) / area(&corners(mesh, face))).sqrt();
    (dense.is_finite() && dense > 0.0).then_some(dense)
}
