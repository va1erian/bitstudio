//! Poses as machines take them: how each part is turned and where it is, with all that it is
//! on worked out. So a figure costs a game no more than as many meshes.

use rivet_mir::space::{Mesh, UNIT};

use super::{Figure, Held, Part, Pose};
use crate::Turn;

/// How far a part may be from the middle of its figure, in units. Machines multiply with it.
const FARTHEST: f64 = 63.0;

/// A figure in one of its poses.
#[derive(Clone, Debug, PartialEq)]
pub struct Posed {
    /// Each part, or nothing for one that is left out.
    pub parts: Vec<Option<Stance>>,
}

/// How a part stands in its figure.
#[derive(Clone, Debug, PartialEq)]
pub struct Stance {
    /// What `x`, `y` and `z` of the mesh add to each of the three, row by row.
    turn: Turn,
    /// Where its middle is, in units.
    pub at: [f64; 3],
}

impl Stance {
    /// Its turn in numbers of 4096 for 1.
    pub fn rows(&self) -> [[i16; 3]; 3] {
        self.turn.rows()
    }

    /// Where a point of its mesh is, in units.
    fn of(&self, point: [i16; 3]) -> [f64; 3] {
        let turned = self.turn.of(point.map(units));
        [0, 1, 2].map(|axis| self.at[axis] + turned[axis])
    }
}

fn units(parts: i16) -> f64 {
    f64::from(parts) / f64::from(UNIT)
}

impl Figure {
    /// How the parts stand in a pose.
    ///
    /// # Errors
    ///
    /// When one is too far away.
    pub fn posed(&self, pose: &Pose) -> Result<Posed, String> {
        let mut parts: Vec<Option<Stance>> = Vec::with_capacity(self.parts.len());
        for (number, part) in self.parts.iter().enumerate() {
            let held = pose.parts.iter().find(|(held, _)| *held == number);
            let below = match part.on {
                Some(on) => parts[on].as_ref(),
                None => None,
            };
            let is_gone = part.on.is_some() && below.is_none();
            let stance = match held {
                _ if is_gone => None,
                Some((_, Held::Off)) => None,
                Some((_, Held::Turned { turn, by })) => Some(part.stands(*turn, *by, below)),
                None => Some(part.stands([0; 3], [0; 3], below)),
            };
            let too_far = |stance: &Stance| stance.at.iter().any(|part| part.abs() > FARTHEST);
            if stance.as_ref().is_some_and(too_far) {
                let name = &part.name;
                return Err(format!(
                    "`{name}` is more than {FARTHEST} units from the middle of the figure"
                ));
            }
            parts.push(stance);
        }
        Ok(Posed { parts })
    }

    /// The figure as it first stands, as one mesh, for whoever only wants to show it.
    /// `meshes` are those of the parts.
    ///
    /// # Errors
    ///
    /// When a part is too far away.
    pub fn still(&self, meshes: &[Option<&Mesh>]) -> Result<Mesh, String> {
        let mut still = Mesh::default();
        let Some(pose) = self.moves.first().and_then(|one| one.poses.first()) else {
            return Ok(still);
        };
        for (stance, mesh) in self.posed(pose)?.parts.iter().zip(meshes) {
            if let (Some(stance), Some(mesh)) = (stance, mesh) {
                stance.add(mesh, &mut still);
            }
        }
        // Either all have a way to look, or none.
        if still.normals.iter().all(|normal| *normal == [0; 3]) {
            still.normals.clear();
        }
        Ok(still)
    }
}

impl Part {
    fn stands(&self, turn: [u16; 3], by: [i16; 3], below: Option<&Stance>) -> Stance {
        let turn = Turn::new(turn);
        let at = [0, 1, 2].map(|axis| units(self.at[axis]) + units(by[axis]));
        match below {
            None => Stance { turn, at },
            Some(below) => {
                let way = below.turn.of(at);
                Stance {
                    turn: below.turn.after(&turn),
                    at: [0, 1, 2].map(|axis| below.at[axis] + way[axis]),
                }
            }
        }
    }
}

impl Stance {
    fn add(&self, mesh: &Mesh, still: &mut Mesh) {
        let first = still.points.len() as u16;
        let way = |normal: &[i16; 3]| {
            let turned = self.turn.of(normal.map(f64::from));
            turned.map(|part| part.round() as i16)
        };
        let points = mesh.points.iter().map(|point| {
            let at = self.of(*point);
            // What is too far stays at the edge.
            at.map(|part| (part * f64::from(UNIT)).round() as i16)
        });
        still.points.extend(points);
        still.normals.extend(mesh.normals.iter().map(way));
        still.normals.resize(still.points.len(), [0; 3]);
        still.faces.extend(mesh.faces.iter().map(|face| {
            let mut face = face.clone();
            face.normal = way(&face.normal);
            for corner in &mut face.corners {
                corner.point += first;
            }
            face
        }));
    }
}
