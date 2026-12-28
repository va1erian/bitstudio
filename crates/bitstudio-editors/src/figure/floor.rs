//! The floor that a figure stands on.

use rivet_mir::space::{Corner, Face, Mesh, UNIT};

/// How many squares there are to each side of the middle. Each is one unit wide.
const SQUARES: i16 = 5;

/// The colours of the squares.
const COLORS: [[u8; 3]; 2] = [[0x58, 0x60, 0x78], [0x48, 0x50, 0x68]];

/// Squares of a unit, by which one sees how large a figure is and how far it goes.
pub fn floor() -> Mesh {
    let mut floor = Mesh::default();
    for x in -SQUARES..SQUARES {
        for z in -SQUARES..SQUARES {
            let first = floor.points.len() as u16;
            let corners = [[x, z], [x, z + 1], [x + 1, z + 1], [x + 1, z]];
            let points = corners.map(|[x, z]| [x * UNIT as i16, 0, z * UNIT as i16]);
            floor.points.extend(points);
            let corner = |number| Corner {
                point: first + number,
                color: COLORS[usize::from((x + z) % 2 != 0)],
                place: [0; 2],
            };
            floor.faces.push(Face {
                corners: [0, 1, 2, 3].map(corner).to_vec(),
                normal: [0, 4096, 0],
                texture: None,
                mix: None,
            });
        }
    }
    floor
}
