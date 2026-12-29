//! New faces between points that are there, and those of a mirror.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rivet_space::{Corner, Draft, Face, Mesh};

use super::super::{Chosen, Numbers, Place, spot, ways};
use super::{difference, dot, normal, turn_over};
use crate::level::Spot;

/// Makes a face of three or four points. It looks as the faces beside it do, or else to where
/// one stands.
pub(in super::super) fn fill(
    draft: &mut Draft,
    points: &Numbers,
    from: Spot,
    color: [u8; 3],
) -> Result<Chosen, String> {
    if !(3..=4).contains(&points.len()) {
        return Err("choose three or four points for a face".to_owned());
    }
    let mesh = draft.mesh();
    let mut around = in_order(mesh, points);
    if is_wrong_way(mesh, &around, from) {
        around.reverse();
    }
    let corner = |point: usize| Corner {
        point,
        place: [0; 2],
        color,
        normal: None,
    };
    let face = Face {
        corners: around.into_iter().map(corner).collect(),
        texture: None,
        mix: None,
        line: 0,
    };
    Ok(Chosen::Faces(draft.add_faces(vec![face])?))
}

/// Points in the order that makes the shortest way around them. No other of four lets no edges
/// cross.
fn in_order(mesh: &Mesh, points: &Numbers) -> Vec<usize> {
    let points: Vec<usize> = points.iter().copied().collect();
    let [a, b, c, d] = points[..] else {
        return points;
    };
    let long = |around: &[usize; 4]| -> f64 {
        let next = around.iter().cycle().skip(1);
        let sides = around.iter().zip(next).map(|(from, to)| {
            let way = difference(spot(mesh.points[*from].at), spot(mesh.points[*to].at));
            dot(way, way).sqrt()
        });
        sides.sum()
    };
    let all = [[a, b, c, d], [a, c, b, d], [a, b, d, c]];
    let shortest = all.into_iter().min_by(|a, b| long(a).total_cmp(&long(b)));
    shortest.unwrap_or(all[0]).to_vec()
}

/// Whether a face with these corners goes along edges as the faces beside it do, which then
/// look the other way.
fn is_wrong_way(mesh: &Mesh, around: &[usize], from: Spot) -> bool {
    let next = around.iter().cycle().skip(1);
    let own: Vec<[usize; 2]> = around.iter().zip(next).map(|(a, b)| [*a, *b]).collect();
    let mut same = 0;
    for [a, b] in mesh.faces.iter().flat_map(ways) {
        same += i32::from(own.contains(&[a, b])) - i32::from(own.contains(&[b, a]));
    }
    if same != 0 {
        return same > 0;
    }
    let corners: Vec<Spot> = around.iter().map(|p| spot(mesh.points[*p].at)).collect();
    dot(normal(&corners), difference(from, corners[0])) < 0.0
}

/// Adds faces as they look in a mirror at `x` 0. They share the points there, and others that
/// are where theirs would be. Faces that are there already, or lie in the mirror, are not
/// added.
pub(in super::super) fn mirror(draft: &mut Draft, faces: &Numbers) -> Result<Chosen, String> {
    let mesh = draft.mesh();
    let place = |point: usize| -> Place {
        let [x, y, z] = mesh.points[point].at;
        [-x, y, z]
    };
    let mut known: HashMap<Place, Vec<usize>> = HashMap::new();
    for (number, point) in mesh.points.iter().enumerate() {
        known.entry(point.at).or_default().push(number);
    }
    let places = |face: &Face| {
        let corners = face.corners.iter();
        from_least(corners.map(|corner| mesh.points[corner.point].at).collect())
    };
    let there: BTreeSet<_> = mesh.faces.iter().map(places).collect();
    let is_new = |face: &&Face| {
        // One that looks the other way at the same place is another face.
        let mirrored = face.corners.iter().rev().map(|corner| place(corner.point));
        let mirrored: Vec<Place> = mirrored.collect();
        let is_in_mirror = mirrored.iter().all(|at| at[0] == 0);
        !is_in_mirror && !there.contains(&from_least(mirrored))
    };
    let new = faces.iter().map(|face| &mesh.faces[*face]).filter(is_new);
    let new: Vec<Face> = new.cloned().collect();
    let theirs: Numbers = new
        .iter()
        .flat_map(|f| &f.corners)
        .map(|c| c.point)
        .collect();
    let mut to: BTreeMap<usize, usize> = BTreeMap::new();
    let mut lacks = Vec::new();
    // Two points of a face may be at one place. They must not become one.
    let mut taken = Numbers::new();
    let free = |place: Place, taken: &Numbers| {
        let there = known.get(&place)?.iter();
        there.copied().find(|other| !taken.contains(other))
    };
    for point in theirs {
        if mesh.points[point].at[0] == 0 {
            to.insert(point, point);
        } else if let Some(other) = free(place(point), &taken) {
            taken.insert(other);
            to.insert(point, other);
        } else {
            lacks.push((point, place(point)));
        }
    }
    let new_places: Vec<Place> = lacks.iter().map(|(_, at)| *at).collect();
    let points = draft.add_points(&new_places)?;
    to.extend(lacks.into_iter().map(|(point, _)| point).zip(points));
    let mirrored = new.into_iter().map(|mut face| {
        // What goes clockwise goes the other way in a mirror.
        turn_over(&mut face);
        for corner in &mut face.corners {
            corner.point = to[&corner.point];
            corner.normal = corner.normal.map(|[x, y, z]| [-x, y, z]);
        }
        face
    });
    let faces = draft.add_faces(mirrored.collect())?;
    if faces.is_empty() {
        return Err("both sides are the same already".to_owned());
    }
    Ok(Chosen::Faces(faces))
}

/// The corners of a face from the one on that makes the least list, so that the same face is the
/// same list wherever it begins.
fn from_least(mut around: Vec<Place>) -> Vec<Place> {
    let turned = (0..around.len()).map(|first| {
        around.rotate_left(usize::from(first > 0));
        around.clone()
    });
    turned.min().unwrap_or_default()
}
