//! Cutting faces in two.

use std::collections::{BTreeMap, BTreeSet};

use rivet_space::{Corner, Draft, Face};

use super::super::chosen::{Edge, edge};
use super::super::{Chosen, Numbers, nearest, ways};

/// Cuts through the middle of edges, and through all faces around the mesh from there: a face
/// of four corners is cut from side to side, so that no edge ends within another.
pub(in super::super) fn cut_through(
    draft: &mut Draft,
    edges: &BTreeSet<Edge>,
) -> Result<Chosen, String> {
    let edges = through(draft, edges);
    if edges.is_empty() {
        return Err("choose an edge to cut around the mesh".to_owned());
    }
    let points = &draft.mesh().points;
    let middles = edges.iter().map(|ends| {
        let [a, b] = ends.map(|point| points[point].at.map(f64::from));
        nearest([0, 1, 2].map(|axis| (a[axis] + b[axis]) / 2.0))
    });
    let middles: Vec<_> = middles.collect();
    let new = draft.add_points(&middles)?;
    let middles: BTreeMap<Edge, usize> = edges.into_iter().zip(new).collect();
    let cuts = draft.mesh().faces.iter().enumerate();
    let cuts = cuts.filter_map(|(number, face)| Some((number, halves(face, &middles)?)));
    let cuts: Vec<_> = cuts.collect();
    for (number, parts) in cuts {
        let parts = with_middle(draft, parts)?;
        replace(draft, number, parts)?;
    }
    let new: Numbers = middles.into_values().collect();
    Ok(Chosen::Points(new).turned(super::super::Kind::Edges, draft.mesh()))
}

/// The edges that are cut with these: on each face of four corners, the one opposite too.
fn through(draft: &Draft, edges: &BTreeSet<Edge>) -> BTreeSet<Edge> {
    let mut opposite: BTreeMap<Edge, Vec<Edge>> = BTreeMap::new();
    for face in &draft.mesh().faces {
        let sides: Vec<Edge> = ways(face).map(edge).collect();
        if let [a, b, c, d] = sides[..] {
            for (one, other) in [(a, c), (b, d), (c, a), (d, b)] {
                opposite.entry(one).or_default().push(other);
            }
        }
    }
    let mut cut = BTreeSet::new();
    let mut next: Vec<Edge> = edges.iter().copied().collect();
    while let Some(one) = next.pop() {
        if cut.insert(one) {
            next.extend(opposite.get(&one).into_iter().flatten());
        }
    }
    cut
}

/// A corner of a part of a face: one that is there, or its middle.
#[derive(Clone, Copy)]
enum Part {
    At(Corner),
    Middle,
}

/// What a face is cut into, if one of its edges is.
fn halves(face: &Face, middles: &BTreeMap<Edge, usize>) -> Option<Vec<Vec<Part>>> {
    let count = face.corners.len();
    let cut = |side: usize| {
        let (from, to) = (face.corners[side % count], face.corners[(side + 1) % count]);
        let point = *middles.get(&edge([from.point, to.point]))?;
        Some(Part::At(between(from, to, point)))
    };
    let at = |corner: usize| Part::At(face.corners[corner % count]);
    let first = (0..count).find(|side| cut(*side).is_some())?;
    // Counted from the first edge that is cut.
    let sides: Vec<Option<Part>> = (first..first + count).map(cut).collect();
    let at = |corner: usize| at(first + corner);
    Some(match sides[..] {
        [Some(a), None, None] => vec![vec![at(0), a, at(2)], vec![a, at(1), at(2)]],
        [Some(a), Some(b), None] => vec![vec![a, at(1), b], vec![at(0), a, b, at(2)]],
        [Some(a), None, Some(c)] => vec![vec![at(0), a, c], vec![a, at(1), at(2), c]],
        [Some(a), Some(b), Some(c)] => vec![
            vec![at(0), a, c],
            vec![a, at(1), b],
            vec![c, b, at(2)],
            vec![a, b, c],
        ],
        [Some(a), None, Some(c), None] => vec![vec![at(0), a, c, at(3)], vec![a, at(1), at(2), c]],
        [Some(a), Some(b), Some(c), Some(d)] => vec![
            vec![at(0), a, Part::Middle, d],
            vec![a, at(1), b, Part::Middle],
            vec![Part::Middle, b, at(2), c],
            vec![d, Part::Middle, c, at(3)],
        ],
        // Opposite edges are cut together.
        _ => return None,
    })
}

/// The corners of the parts of a face, with a new point for its middle if they have that.
fn with_middle(draft: &mut Draft, parts: Vec<Vec<Part>>) -> Result<Vec<Vec<Corner>>, String> {
    let has_middle = parts
        .iter()
        .flatten()
        .any(|part| matches!(part, Part::Middle));
    // The middle is that of the points in the middle of two opposite edges.
    let (Some(Part::At(a)), Some(Part::At(c)), true) = (
        parts.first().and_then(|part| part.get(1)).copied(),
        parts.get(2).and_then(|part| part.last()).copied(),
        has_middle,
    ) else {
        let known = |part: &Part| match part {
            Part::At(corner) => Some(*corner),
            Part::Middle => None,
        };
        let parts = parts.iter();
        return Ok(parts
            .map(|part| part.iter().filter_map(known).collect())
            .collect());
    };
    let points = &draft.mesh().points;
    let [from, to] = [a, c].map(|corner| points[corner.point].at.map(f64::from));
    let at = nearest([0, 1, 2].map(|axis| (from[axis] + to[axis]) / 2.0));
    let new = draft.add_points(&[at])?;
    let middle = between(a, c, new.first().copied().unwrap_or_default());
    let known = |part: Part| match part {
        Part::At(corner) => corner,
        Part::Middle => middle,
    };
    let parts = parts.into_iter();
    Ok(parts
        .map(|part| part.into_iter().map(known).collect())
        .collect())
}

/// What a corner in the middle between two is like.
fn between(from: Corner, to: Corner, point: usize) -> Corner {
    let half = |a: u16, b: u16| ((u32::from(a) + u32::from(b)) / 2) as u16;
    let normal = from.normal.zip(to.normal).and_then(|(a, b)| {
        let way = [0, 1, 2].map(|axis| f64::from(a[axis]) + f64::from(b[axis]));
        Some(super::with_length(way, 4096.0)?.map(|part| part.round() as i16))
    });
    Corner {
        point,
        place: [0, 1].map(|axis| half(from.place[axis], to.place[axis])),
        color: [0, 1, 2].map(|part| from.color[part].midpoint(to.color[part])),
        normal,
    }
}

/// Puts the first part where a face was, and the others behind the last.
fn replace(draft: &mut Draft, face: usize, parts: Vec<Vec<Corner>>) -> Result<(), String> {
    let mut parts = parts.into_iter();
    let Some(first) = parts.next() else {
        return Ok(());
    };
    draft.face_mut(face).corners = first;
    let like = draft.mesh().faces[face].clone();
    let others = parts.map(|corners| Face {
        corners,
        ..like.clone()
    });
    draft.add_faces(others.collect())?;
    Ok(())
}

/// Cuts all faces of four corners in two that have two points at opposite ones.
pub(in super::super) fn cut_between(draft: &mut Draft, points: &Numbers) -> Result<Chosen, String> {
    let is_chosen = |corner: &Corner| points.contains(&corner.point);
    let cuts = draft.mesh().faces.iter().enumerate();
    let cuts = cuts.filter_map(|(number, face)| {
        let [a, b, c, d] = face.corners[..] else {
            return None;
        };
        match [a, b, c, d].each_ref().map(is_chosen) {
            [true, false, true, false] => Some((number, vec![vec![a, b, c], vec![a, c, d]])),
            [false, true, false, true] => Some((number, vec![vec![a, b, d], vec![b, c, d]])),
            _ => None,
        }
    });
    let cuts: Vec<_> = cuts.collect();
    if cuts.is_empty() {
        return Err("choose two points at opposite corners of a face to cut it there".to_owned());
    }
    for (number, parts) in cuts {
        replace(draft, number, parts)?;
    }
    Ok(Chosen::Points(points.clone()))
}
