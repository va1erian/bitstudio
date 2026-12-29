//! Faces put together for the RSP, which works on a batch of them at once.

use std::collections::HashMap;

use rivet_mir::space::{Mesh, Texture};

use super::pieces::{Corner, Piece, pieces};
use crate::modes::Kind;
use crate::rdp::Window;
use crate::texture;

/// The most corners of a batch, and how many the RSP works on at once
/// (`microcode/orders.rsp`).
pub const CORNERS: usize = 48;
pub const AT_ONCE: usize = 8;
/// The most triangles of a batch.
pub const TRIANGLES: usize = 112;

/// Faces that are drawn alike and share their corners.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub kind: Kind,
    /// The texture and the part of it that the faces have.
    pub texture: Option<(u16, Window)>,
    pub corners: Vec<Corner>,
    /// Triangles, by the numbers of their corners.
    pub triangles: Vec<[u8; 3]>,
    /// The number of each corner.
    known: HashMap<Corner, u8>,
}

/// A sphere around the corners of a batch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sphere {
    pub middle: [i16; 3],
    pub radius: u16,
}

/// The batches of a mesh: those that cover what is behind them, and then those that do not,
/// each with one piece, as they have to be sorted.
pub fn batches(mesh: &Mesh, textures: &[Texture]) -> [Vec<Batch>; 2] {
    let [mut covering, mut mixed] = [Vec::new(), Vec::new()];
    for face in &mesh.faces {
        for piece in pieces(mesh, face, textures) {
            if piece.mix.is_some() {
                let mut batch = Batch::new(&piece);
                batch.add(&piece);
                mixed.push(batch);
                continue;
            }
            let found = covering
                .iter()
                .position(|b: &Batch| b.has_room(&piece, textures));
            let at = found.unwrap_or_else(|| {
                covering.push(Batch::new(&piece));
                covering.len() - 1
            });
            covering[at].add(&piece);
        }
    }
    [covering, mixed]
}

impl Batch {
    /// An empty one for faces like this.
    fn new(piece: &Piece) -> Batch {
        Batch {
            kind: Kind {
                is_textured: piece.texture.is_some(),
                mix: piece.mix,
            },
            texture: piece.texture,
            corners: Vec::new(),
            triangles: Vec::new(),
            known: HashMap::new(),
        }
    }

    fn has_room(&self, piece: &Piece, textures: &[Texture]) -> bool {
        let fits = match (self.texture, piece.texture) {
            (None, None) => true,
            (Some((mine, all)), Some((other, window))) => {
                let size = texture::size(&textures[usize::from(mine)]);
                mine == other && texture::fits(size, around(all, window))
            }
            _ => false,
        };
        let new = piece.corners.iter().filter(|c| !self.known.contains_key(c));
        fits && self.corners.len() + new.count() <= CORNERS
            && self.triangles.len() + piece.corners.len() - 2 <= TRIANGLES
    }

    fn add(&mut self, piece: &Piece) {
        if let (Some((_, all)), Some((_, window))) = (&mut self.texture, piece.texture) {
            *all = around(*all, window);
        }
        let mut numbers = Vec::with_capacity(piece.corners.len());
        for corner in &piece.corners {
            let next = self.corners.len() as u8;
            let number = *self.known.entry(*corner).or_insert(next);
            if number == next {
                self.corners.push(*corner);
            }
            numbers.push(number);
        }
        // The same halves of a face with four corners as elsewhere: from the last corner on.
        let [first @ .., last] = &numbers[..] else {
            return;
        };
        self.triangles
            .extend(first.windows(2).map(|two| [two[0], two[1], *last]));
    }

    /// What is around all of it.
    pub fn sphere(&self) -> Sphere {
        sphere(self.corners.iter().map(|corner| corner.point))
    }
}

/// The smallest window that has both.
fn around(a: Window, b: Window) -> Window {
    Window {
        from: [0, 1].map(|axis| a.from[axis].min(b.from[axis])),
        to: [0, 1].map(|axis| a.to[axis].max(b.to[axis])),
    }
}

/// A sphere around some points. Its middle is that of the box around them.
pub fn sphere(points: impl Iterator<Item = [i16; 3]> + Clone) -> Sphere {
    let along = |axis: usize| points.clone().map(move |point| i32::from(point[axis]));
    let middle = [0, 1, 2].map(|axis| {
        let (least, most) = (along(axis).min(), along(axis).max());
        (least.unwrap_or_default() + most.unwrap_or_default()) / 2
    });
    let far = points.map(|point| {
        let square = |axis: usize| (f64::from(point[axis]) - f64::from(middle[axis])).powi(2);
        [0, 1, 2].map(square).iter().sum::<f64>()
    });
    let radius = far.fold(0.0, f64::max).sqrt().ceil();
    Sphere {
        middle: middle.map(|n| n as i16),
        radius: radius as u16,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::{self, Face, Mix};

    /// A floor of so many squares on each side.
    fn floor(side: u16, mix: Option<Mix>) -> Mesh {
        let across = side + 1;
        let points = (0..across * across).map(|n| [n % across, n / across]);
        let corner = |point| space::Corner {
            point,
            color: [99; 3],
            place: [0; 2],
        };
        let square = |n: u16| {
            let at = n / side * across + n % side;
            [at, at + 1, at + across + 1, at + across].map(corner)
        };
        let face = |n: u16| Face {
            corners: square(n).into(),
            normal: [0, 4096, 0],
            texture: None,
            mix,
        };
        Mesh {
            points: points
                .map(|[x, z]| [x as i16 * 256, 0, z as i16 * 256])
                .collect(),
            normals: Vec::new(),
            faces: (0..side * side).map(face).collect(),
        }
    }

    #[test]
    fn faces_share_their_corners() {
        let [covering, mixed] = batches(&floor(4, None), &[]);
        assert_eq!((covering.len(), mixed.len()), (1, 0));
        assert_eq!(covering[0].corners.len(), 25);
        assert_eq!(covering[0].triangles.len(), 32);
        assert_eq!(covering[0].triangles[..2], [[0, 1, 3], [1, 2, 3]]);
    }

    #[test]
    fn no_batch_is_too_large() {
        let mesh = floor(20, None);
        let [covering, _] = batches(&mesh, &[]);
        let triangles: usize = covering.iter().map(|batch| batch.triangles.len()).sum();
        assert_eq!(triangles, 800);
        for batch in &covering {
            assert!(batch.corners.len() <= CORNERS && batch.triangles.len() <= TRIANGLES);
        }
    }

    #[test]
    fn what_is_mixed_is_alone() {
        let [covering, mixed] = batches(&floor(3, Some(Mix::Half)), &[]);
        assert_eq!((covering.len(), mixed.len()), (0, 9));
        assert_eq!(mixed[0].triangles, [[0, 1, 3], [1, 2, 3]]);
        assert_eq!(mixed[0].sphere().middle, [128, 0, 128]);
    }

    #[test]
    fn a_sphere_is_around_its_points() {
        let far = [[i16::MIN; 3], [i16::MAX; 3]];
        assert_eq!(sphere(far.into_iter()).radius, 56_756);
        assert_eq!(sphere([[3, 4, 5]].into_iter()).radius, 0);
        assert_eq!(sphere([].into_iter()), Sphere::default());
    }
}
