//! The bodies that a new mesh begins with.

use rivet_mir::space::UNIT;
use rivet_space::{Corner, Draft, Face};

use super::super::{Chosen, Place};

/// Half a unit.
const HALF: i16 = (UNIT / 2) as i16;
/// A whole one.
const WHOLE: i16 = UNIT as i16;
/// How many sides a cylinder has.
const SIDES: usize = 8;

/// A simple body of one unit, which stands on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solid {
    /// A cube.
    Box,
    /// An upright pillar with eight sides.
    Cylinder,
    /// One face that lies on the ground.
    Square,
}

impl Solid {
    /// All of them.
    pub const ALL: [Solid; 3] = [Solid::Box, Solid::Cylinder, Solid::Square];

    /// Its name on a button.
    pub fn label(self) -> &'static str {
        match self {
            Solid::Box => "Box",
            Solid::Cylinder => "Cylinder",
            Solid::Square => "Square",
        }
    }

    /// Where it stands, clockwise from above.
    fn around(self) -> Vec<[i16; 2]> {
        match self {
            Solid::Box | Solid::Square => {
                vec![[-HALF, HALF], [HALF, HALF], [HALF, -HALF], [-HALF, -HALF]]
            }
            Solid::Cylinder => {
                let turn = std::f64::consts::TAU / SIDES as f64;
                let at = |side: usize| {
                    // Half a side farther, so that flat ones look along the axes.
                    let (x, z) = ((side as f64 + 0.5) * turn).sin_cos();
                    [x, z].map(|part| (part * f64::from(HALF)).round() as i16)
                };
                (0..SIDES).map(at).collect()
            }
        }
    }

    /// Its points, and the points of each face.
    fn shape(self) -> (Vec<Place>, Vec<Vec<usize>>) {
        let around = self.around();
        let count = around.len();
        let ring = |high: i16| around.iter().map(move |[x, z]| [*x, high, *z]);
        // A flat lid with an even number of corners is as many faces of four as fit.
        let lids = (1..count / 2).map(|n| (n - 1, n, count - 1 - n, count - n));
        let lids: Vec<_> = lids.map(|(a, b, c, d)| vec![a, b, c, d]).collect();
        if self == Solid::Square {
            return (ring(0).collect(), lids);
        }
        let below = lids.iter().map(|lid| {
            let lid = lid.iter().rev();
            lid.map(|point| point + count).collect()
        });
        let sides = (0..count).map(|side| {
            let next = (side + 1) % count;
            vec![next, side, side + count, next + count]
        });
        let faces = lids.iter().cloned().chain(sides).chain(below).collect();
        (ring(WHOLE).chain(ring(0)).collect(), faces)
    }

    /// Adds it to a mesh, and chooses its faces.
    pub(in super::super) fn add(self, draft: &mut Draft, color: [u8; 3]) -> Result<Chosen, String> {
        let (places, faces) = self.shape();
        let points = draft.add_points(&places)?;
        let corner = |point: usize| Corner {
            point: points[point],
            place: [0; 2],
            color,
            normal: None,
        };
        let face = |face: Vec<usize>| Face {
            corners: face.into_iter().map(corner).collect(),
            texture: None,
            mix: None,
            line: 0,
        };
        let faces = draft.add_faces(faces.into_iter().map(face).collect())?;
        Ok(Chosen::Faces(faces))
    }
}
