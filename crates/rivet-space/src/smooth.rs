//! Light that falls smoothly on a mesh: where its points look.
//!
//! A machine works out the light for each point and spreads it over the faces around. So
//! a point that is on an edge, where faces look different ways, has to be there more than once.

use std::collections::HashMap;

use rivet_mir::space::{self, MAX_POINTS};

use crate::build::{ONE, cross, scaled};
use crate::{Error, Mesh};

/// Ways that differ by no more than this in each of their numbers are the same, which is
/// less than a degree.
const NEARLY: u16 = 32;

/// The ways that the corners of faces look, face by face.
type Ways = Vec<Vec<[i16; 3]>>;

/// Gives the points of what `mesh` was built as a way to look, if it says that some should
/// have one. The faces are still in the order of the file.
///
/// # Errors
///
/// When there are too many points then.
pub(crate) fn smooth(mesh: &Mesh, built: &mut space::Mesh) -> Result<(), Error> {
    let ways = ways(mesh, built);
    if ways.iter().all(Vec::is_empty) {
        return Ok(());
    }
    let mut points = Vec::new();
    let mut normals = Vec::new();
    let mut known = HashMap::new();
    for (index, (face, ways)) in built.faces.iter_mut().zip(ways).enumerate() {
        // The points of a face that looks one way take no light of their own.
        let is_smooth = !ways.is_empty();
        for (number, corner) in face.corners.iter_mut().enumerate() {
            let way = ways.get(number).copied().unwrap_or_default();
            corner.point = *known.entry((corner.point, way)).or_insert_with(|| {
                points.push(built.points[usize::from(corner.point)]);
                normals.push(way);
                (points.len() - 1) as u16
            });
        }
        if is_smooth {
            face.normal = [0; 3];
        }
        if points.len() > MAX_POINTS {
            return Err(Error {
                line: mesh.faces[index].line,
                message: format!(
                    "with smooth light, a point counts for each way that its faces look, and \
                     a mesh has at most {MAX_POINTS}"
                ),
            });
        }
    }
    (built.points, built.normals) = (points, normals);
    Ok(())
}

/// Where the corners of each face look; nothing for one that looks one way.
fn ways(mesh: &Mesh, built: &space::Mesh) -> Ways {
    let given = mesh.faces.iter().map(|face| {
        let ways = face.corners.iter().map(|corner| corner.normal);
        ways.collect::<Option<Vec<_>>>().unwrap_or_default()
    });
    let ways: Ways = match mesh.smooth {
        Some(degrees) => bent(mesh, built, f64::from(degrees).to_radians().cos()),
        None => given.collect(),
    };
    let same = |ways: Vec<[i16; 3]>| {
        let apart = |way: &[i16; 3]| {
            let parts = way.iter().zip(ways[0]);
            parts.map(|(a, b)| a.abs_diff(b)).any(|by| by > NEARLY)
        };
        let differs = ways.iter().any(apart);
        if differs { ways } else { Vec::new() }
    };
    ways.into_iter().map(same).collect()
}

/// The mean of the ways that the faces around a corner look, of those that are turned less
/// than so much against its own. Large faces count more.
fn bent(mesh: &Mesh, built: &space::Mesh, least: f64) -> Ways {
    let normals: Vec<[f64; 3]> = (built.faces.iter())
        .map(|face| face.normal.map(|part| f64::from(part) / ONE))
        .collect();
    let areas: Vec<[f64; 3]> = mesh.faces.iter().map(|f| cross(mesh, &f.corners)).collect();
    let mut around = vec![Vec::new(); mesh.points.len()];
    for (number, face) in mesh.faces.iter().enumerate() {
        for corner in &face.corners {
            around[corner.point].push(number);
        }
    }
    let way = |own: usize, point: usize| {
        let near = |other: &&usize| {
            let along = normals[own].iter().zip(normals[**other]);
            // The numbers of a way are rounded.
            along.map(|(a, b)| a * b).sum::<f64>() >= least - 0.001
        };
        let sum = around[point].iter().filter(near).fold([0.0; 3], |sum, n| {
            [0, 1, 2].map(|axis| sum[axis] + areas[*n][axis])
        });
        scaled(sum).unwrap_or(built.faces[own].normal)
    };
    let face = |(own, face): (usize, &crate::Face)| {
        let corners = face.corners.iter();
        corners.map(|corner| way(own, corner.point)).collect()
    };
    mesh.faces.iter().enumerate().map(face).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A roof of two sides, which are turned by 53° against each other, and its gable.
    const ROOF: &str = "point a -1 0 -1\npoint b 0 0.5 -1\npoint c 1 0 -1
point d -1 0 1\npoint e 0 0.5 1\npoint f 1 0 1
face a d e b\nface b e f c\nface a b c\n";

    fn built(first: &str) -> space::Mesh {
        let mesh = Mesh::parse(&format!("{first}\n{ROOF}")).expect("it is right");
        mesh.build(&[]).expect("it can be built")
    }

    #[test]
    fn nothing_is_smooth_unless_it_is_asked_for() {
        for first in ["", "smooth 50"] {
            let mesh = built(first);
            assert_eq!((mesh.points.len(), mesh.normals.len()), (6, 0), "{first}");
            assert!(mesh.faces.iter().all(|face| face.normal != [0; 3]));
        }
    }

    #[test]
    fn a_ridge_looks_up_and_a_gable_stays_flat() {
        let mesh = built("smooth 60");
        // The gable comes first, as it has three corners. Its points are there twice.
        assert_eq!(mesh.points.len(), 9);
        let ways = |face: usize| {
            let corners = mesh.faces[face].corners.iter();
            corners
                .map(|corner| mesh.normals[usize::from(corner.point)])
                .collect::<Vec<_>>()
        };
        assert_eq!(mesh.faces[0].normal, [0, 0, -4096]);
        assert_eq!(ways(0), [[0; 3]; 3]);
        let (left, up, right) = ([-1832, 3664, 0], [0, 4096, 0], [1832, 3664, 0]);
        assert_eq!(
            (mesh.faces[1].normal, ways(1)),
            ([0; 3], vec![left, left, up, up])
        );
        assert_eq!(
            (mesh.faces[2].normal, ways(2)),
            ([0; 3], vec![up, up, right, right])
        );
        // The two at the ridge are shared.
        let points = |face: usize| mesh.faces[face].corners.iter().map(|c| c.point);
        assert!(
            points(1)
                .skip(2)
                .all(|point| points(2).any(|other| other == point))
        );
    }

    #[test]
    fn a_mesh_with_too_many_ways_is_refused() {
        // A fan with a sharp edge between every two faces, which all have to have their own
        // points, and a bent one that makes the mesh smooth.
        let count = MAX_POINTS - 1;
        let mut source = String::from("smooth 10\npoint m 0 0 0\n");
        for n in 0..count {
            let angle = n as f64 * 2.4;
            let (x, z) = (angle.sin() * 50.0, angle.cos() * 50.0);
            source += &format!("point p{n} {x} {} {z}\n", (n % 97) as f64 - 48.0);
        }
        for n in 0..count - 1 {
            source += &format!("face m p{n} p{}\n", n + 1);
        }
        let mesh = Mesh::parse(&source).expect("it is right");
        let problem = mesh.build(&[]).expect_err("too many");
        assert!(problem.line > count, "{problem}");
        assert!(problem.message.contains("at most 1024"), "{problem}");
    }
}
