//! Pulling faces and edges out of a mesh.

use std::collections::{BTreeMap, BTreeSet};

use rivet_space::{Corner, Draft, Face};

use super::super::chosen::{Edge, edge};
use super::super::{Chosen, Numbers, corners, spot, ways};
use super::lay::pixels_per_unit;
use super::{Sizes, cross, difference, dot, islands, lay, looks, moved, normal, sum, with_length};
use crate::level::Spot;

/// Moves faces out by so many parts of a unit, those that hang together as one, and puts new
/// ones between them and where they were.
pub(in super::super) fn extrude_faces(
    draft: &mut Draft,
    faces: &Numbers,
    out: f64,
    sizes: &Sizes,
) -> Result<Chosen, String> {
    if faces.is_empty() {
        return Err("choose faces or edges to extrude".to_owned());
    }
    for island in islands(draft.mesh(), faces, |_, _| true) {
        extrude_island(draft, &island, out, sizes)?;
    }
    Ok(Chosen::Faces(faces.clone()))
}

fn extrude_island(
    draft: &mut Draft,
    faces: &Numbers,
    out: f64,
    sizes: &Sizes,
) -> Result<(), String> {
    let mesh = draft.mesh();
    let look = |face: &usize| with_length(looks(mesh, *face), 1.0).unwrap_or_default();
    let look = faces.iter().map(look).fold([0.0; 3], sum);
    let Some(way) = with_length(look, out) else {
        return Err("these faces look into all directions, so that there is no out".to_owned());
    };
    let rim = rim(draft, faces);
    // What others have too must stay where it is.
    let theirs = |number: &usize| mesh.faces[*number].corners.iter().map(|c| c.point);
    let points: Numbers = faces.iter().flat_map(theirs).collect();
    let others = (0..mesh.faces.len()).filter(|number| !faces.contains(number));
    let mut stay: Numbers = others
        .flat_map(|n| theirs(&n).collect::<Vec<_>>())
        .collect();
    stay.extend(rim.iter().flat_map(|side| side.way));
    let doubled: Vec<usize> = points.intersection(&stay).copied().collect();
    let places: Vec<_> = points.iter().map(|point| mesh.points[*point].at).collect();
    let copies: Vec<_> = doubled.iter().map(|point| mesh.points[*point].at).collect();

    let copies = draft.add_points(&copies)?;
    let new: BTreeMap<usize, usize> = doubled.into_iter().zip(copies).collect();
    let walls = rim.iter().map(|side| side.wall(&new)).collect();
    let walls = draft.add_faces(walls)?;
    for face in faces {
        for corner in &mut draft.face_mut(*face).corners {
            corner.point = new.get(&corner.point).copied().unwrap_or(corner.point);
        }
    }
    for (point, at) in points.iter().zip(places) {
        draft.move_point(new.get(point).copied().unwrap_or(*point), moved(at, way));
    }
    lay_walls(draft, &rim, &walls, sizes);
    Ok(())
}

/// An edge at which a new face begins.
struct Side {
    /// Its points, in the order that the face there has them.
    way: [usize; 2],
    /// The corners there.
    ends: [Corner; 2],
    /// The face it is of, without its corners.
    like: Face,
    /// How many pixels of its texture that face has for each unit.
    dense: Option<f64>,
}

impl Side {
    /// All sides of a face.
    fn of(draft: &Draft, face: usize) -> Vec<Side> {
        let mesh = draft.mesh();
        let like = &mesh.faces[face];
        let dense = pixels_per_unit(mesh, face);
        let side = |(number, way): (usize, [usize; 2])| {
            let next = (number + 1) % like.corners.len();
            Side {
                way,
                ends: [like.corners[number], like.corners[next]],
                like: Face {
                    corners: Vec::new(),
                    ..like.clone()
                },
                dense,
            }
        };
        ways(like).enumerate().map(side).collect()
    }

    /// The face from an edge to where its points went.
    fn wall(&self, new: &BTreeMap<usize, usize>) -> Face {
        let [from, to] = self.ends;
        let gone = |corner: Corner| Corner {
            point: new.get(&corner.point).copied().unwrap_or(corner.point),
            ..corner
        };
        // The edge where it was is as the moved face had it, and so its neighbour still goes
        // the other way there.
        let corners = [from, to, gone(to), gone(from)];
        let corners = corners.map(|corner| Corner {
            normal: None,
            ..corner
        });
        Face {
            corners: corners.to_vec(),
            ..self.like.clone()
        }
    }
}

/// The edges of `faces` at which none of the others of them goes on.
fn rim(draft: &Draft, faces: &Numbers) -> Vec<Side> {
    let mesh = draft.mesh();
    let all = faces.iter().flat_map(|face| ways(&mesh.faces[*face]));
    let all: BTreeSet<[usize; 2]> = all.collect();
    let sides = faces.iter().flat_map(|face| Side::of(draft, *face));
    sides
        .filter(|Side { way: [a, b], .. }| !all.contains(&[*b, *a]))
        .collect()
}

/// Lays new faces on the texture that each has from the one beside it, as large as there.
fn lay_walls(draft: &mut Draft, sides: &[Side], walls: &Numbers, sizes: &Sizes) {
    for (side, wall) in sides.iter().zip(walls) {
        let size = side.like.texture.and_then(|texture| *sizes.get(texture)?);
        if let Some(size) = size {
            lay(draft, &Numbers::from([*wall]), size, side.dense);
        }
    }
}

/// Adds a face at each edge that has only one, in the plane of that and so many parts of a
/// unit long.
pub(in super::super) fn extrude_edges(
    draft: &mut Draft,
    edges: &BTreeSet<Edge>,
    out: f64,
    sizes: &Sizes,
) -> Result<Chosen, String> {
    let sides = open_sides(draft, edges);
    if sides.is_empty() {
        return Err("choose edges with a face on one side only to extrude them".to_owned());
    }
    let mut outward: BTreeMap<usize, Spot> = BTreeMap::new();
    for (side, way) in &sides {
        for point in side.way {
            let all = outward.entry(point).or_default();
            *all = sum(*all, *way);
        }
    }
    let mesh = draft.mesh();
    let places = outward.iter().map(|(point, way)| {
        let way = with_length(*way, out).unwrap_or([0.0, out, 0.0]);
        moved(mesh.points[*point].at, way)
    });
    let places: Vec<_> = places.collect();
    let new = draft.add_points(&places)?;
    let new: BTreeMap<usize, usize> = outward.keys().copied().zip(new).collect();
    let walls = sides.iter().map(|(side, _)| {
        let mut wall = side.wall(&new);
        // Here the face at the edge stays, and the new one goes on at it.
        wall.corners.reverse();
        wall
    });
    let walls = draft.add_faces(walls.collect())?;
    let sides: Vec<Side> = sides.into_iter().map(|(side, _)| side).collect();
    lay_walls(draft, &sides, &walls, sizes);
    let gone = sides.iter().map(|side| edge(side.way.map(|p| new[&p])));
    Ok(Chosen::Edges(gone.collect()))
}

/// The edges of `edges` that have one face, and which way is out of that.
fn open_sides(draft: &Draft, edges: &BTreeSet<Edge>) -> Vec<(Side, Spot)> {
    let mesh = draft.mesh();
    let mut count: BTreeMap<Edge, usize> = BTreeMap::new();
    for way in mesh.faces.iter().flat_map(ways) {
        *count.entry(edge(way)).or_default() += 1;
    }
    let mut sides = Vec::new();
    for (number, face) in mesh.faces.iter().enumerate() {
        let corners = corners(mesh, face);
        let middle = corners.iter().fold([0.0; 3], |all, at| sum(all, *at));
        let middle = middle.map(|part| part / corners.len() as f64);
        for side in Side::of(draft, number) {
            let there = edge(side.way);
            if !edges.contains(&there) || count[&there] != 1 {
                continue;
            }
            let [from, to] = side.way.map(|point| spot(mesh.points[point].at));
            let way = cross(difference(to, from), normal(&corners));
            // Upright on the edge in the plane of the face, away from its middle.
            let is_in = dot(way, difference(middle, from)) > 0.0;
            let way = with_length(way, if is_in { -1.0 } else { 1.0 });
            sides.push((side, way.unwrap_or_default()));
        }
    }
    sides
}
