//! From what is written to what programs hold.

use rivet_mir::space::{self, PLAIN};

use crate::smooth::smooth;
use crate::{Corner, Error, Face, Mesh};

/// The length of a normal.
pub(crate) const ONE: f64 = 4096.0;

/// A texture of the program, for a mesh that names it.
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    /// Its number in the program.
    pub number: u16,
    /// Its width and height.
    pub size: [u16; 2],
}

impl Mesh {
    /// The mesh for a program that has `skins` for its textures, in the same order.
    ///
    /// Faces that are alike are together in it, because a machine draws many of a kind
    /// faster than one of each. That is done here, for all machines, as the order says
    /// which of two faces that are as deep is in front.
    ///
    /// # Errors
    ///
    /// A face without an area, or with a corner that is not on its texture; more points than
    /// there may be, as those with [smooth](Mesh::smooth) light count for each way they look.
    pub fn build(&self, skins: &[Skin]) -> Result<space::Mesh, Error> {
        let faces = self.faces.iter().map(|face| {
            let built = self.face(face, skins);
            built.map_err(|message| Error {
                line: face.line,
                message,
            })
        });
        let mut mesh = space::Mesh {
            points: self.points.iter().map(|point| point.at).collect(),
            normals: Vec::new(),
            faces: faces.collect::<Result<_, _>>()?,
        };
        smooth(self, &mut mesh)?;
        let kind = |face: &space::Face| {
            let is_textured = face.texture.is_some();
            (face.mix, is_textured, face.corners.len(), face.is_plain())
        };
        mesh.faces.sort_by_key(kind);
        Ok(mesh)
    }

    /// The faces that [`build`](Mesh::build) would refuse, by their numbers, and why.
    pub fn refused(&self, skins: &[Skin]) -> Vec<(usize, String)> {
        let faces = self.faces.iter().enumerate();
        let refused = faces.filter_map(|(n, face)| Some((n, self.face(face, skins).err()?)));
        refused.collect()
    }

    fn face(&self, face: &Face, skins: &[Skin]) -> Result<space::Face, String> {
        let corners = &face.corners;
        let skin = face.texture.and_then(|number| skins.get(number)).copied();
        if let Some(Skin { size: [w, h], .. }) = skin
            && let Some([x, y]) = (corners.iter().map(|c| c.place)).find(|[x, y]| *x > w || *y > h)
        {
            return Err(format!("{x},{y} is not on the texture, which is {w}x{h}"));
        }
        let ends = [0, 1].map(|axis| far_end(corners.iter().map(|c| c.place[axis])));
        let corner = |corner: &Corner| space::Corner {
            point: corner.point as u16,
            color: skin.map_or(corner.color, |_| corner.color.map(tint)),
            place: skin.map_or([0; 2], |skin| {
                [0, 1].map(|axis| within(corner.place[axis], ends[axis], skin.size[axis]))
            }),
        };
        Ok(space::Face {
            corners: corners.iter().map(corner).collect(),
            normal: self.normal(corners).ok_or("the face has no area")?,
            texture: skin.map(|skin| skin.number),
            mix: face.mix,
        })
    }

    /// Where a face looks. For one of four corners it is what is upright on both of
    /// its diagonals, also if it is a little bent.
    pub(crate) fn normal(&self, corners: &[Corner]) -> Option<[i16; 3]> {
        scaled(cross(self, corners))
    }
}

/// A way that is upright on a face, and as long as twice its area.
pub(crate) fn cross(mesh: &Mesh, corners: &[Corner]) -> [f64; 3] {
    let at = |n: usize| mesh.points[corners[n].point].at.map(f64::from);
    let way = |from: usize, to: usize| {
        let (from, to) = (at(from), at(to));
        [0, 1, 2].map(|axis| to[axis] - from[axis])
    };
    let (a, b) = match corners.len() {
        3 => (way(0, 1), way(0, 2)),
        _ => (way(0, 2), way(1, 3)),
    };
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A way with the length of a normal, if it has any.
pub(crate) fn scaled(way: [f64; 3]) -> Option<[i16; 3]> {
    let length = way.iter().map(|part| part * part).sum::<f64>().sqrt();
    (length > 0.0).then(|| way.map(|part| (part / length * ONE).round() as i16))
}

/// The far edge of the part of a texture that is on a face, if it has any width.
fn far_end(places: impl Iterator<Item = u16> + Clone) -> Option<u16> {
    let (least, most) = (places.clone().min()?, places.max()?);
    (least < most).then_some(most)
}

/// The pixel that a corner takes. One at the far edge takes the last pixel before it:
/// what is behind it belongs to something else, and 256 is not a number of the chip.
fn within(place: u16, end: Option<u16>, size: u16) -> u8 {
    let inside = if Some(place) == end { place - 1 } else { place };
    inside.min(size.saturating_sub(1)).min(255) as u8
}

/// A colour on a texture: white is [`PLAIN`] there.
fn tint(part: u8) -> u8 {
    ((u16::from(part) * u16::from(PLAIN) + 127) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const POINTS: &str = "texture t t.png\npoint a -1 1 -1\npoint b 1 1 -1\npoint c 1 -1 -1\npoint d -1 -1 -1\npoint e 0 1 -1\n";

    fn built(faces: &str, size: [u16; 2]) -> Result<space::Mesh, Error> {
        let mesh = Mesh::parse(&format!("{POINTS}{faces}")).expect("it is right");
        mesh.build(&[Skin { number: 7, size }])
    }

    #[test]
    fn a_face_looks_to_where_its_corners_go_clockwise() {
        let mesh = built("face a b c\nface d c b a\nface a b c d", [8, 8]).expect("it is right");
        let normals: Vec<_> = mesh.faces.iter().map(|face| face.normal).collect();
        assert_eq!(normals, [[0, 0, -4096], [0, 0, 4096], [0, 0, -4096]]);
    }

    #[test]
    fn a_corner_at_the_far_edge_takes_the_last_pixel() {
        let line = "face a:256,0 b:0,0 c:0,8 d:256,8 texture=t";
        let mesh = built(line, [256, 8]).expect("it is right");
        let face = &mesh.faces[0];
        let places: Vec<_> = face.corners.iter().map(|c| c.place).collect();
        assert_eq!(places, [[255, 0], [0, 0], [0, 7], [255, 7]]);
        assert_eq!(face.texture, Some(7));
        // One pixel on the whole face, also one that is not there.
        for (line, place) in [
            ("face a:3,3 b:3,3 c:3,3 texture=t", [3, 3]),
            ("face a:8,3 b:8,3 c:8,3 texture=t", [7, 3]),
        ] {
            let mesh = built(line, [8, 8]).expect("it is right");
            assert!(mesh.faces[0].corners.iter().all(|c| c.place == place));
        }
    }

    #[test]
    fn white_leaves_a_texture_as_it_is() {
        let line = "face a:0,0:#ff8000 b:0,8 c:8,8 texture=t";
        let mesh = built(line, [8, 8]).expect("it is right");
        assert_eq!(mesh.faces[0].corners[0].color, [PLAIN, 64, 0]);
        assert_eq!(mesh.faces[0].corners[1].color, [PLAIN; 3]);
        let mesh = built("face a:#ff8000 b c", [8, 8]).expect("it is right");
        assert_eq!(mesh.faces[0].corners[0].color, [255, 128, 0]);
    }

    #[test]
    fn faces_that_are_alike_are_together_in_their_order() {
        let source = "face a b c d\nface a b c\nface a:0,0 b:0,1 c:1,1 texture=t\n\
                      face d c b a\nface b c d";
        let mesh = built(source, [8, 8]).expect("it is right");
        let faces = mesh.faces.iter().map(|face| {
            let points = face.corners.iter().map(|corner| corner.point);
            (face.texture.is_some(), points.collect::<Vec<_>>())
        });
        let expected = [
            (false, vec![0, 1, 2]),
            (false, vec![1, 2, 3]),
            (false, vec![0, 1, 2, 3]),
            (false, vec![3, 2, 1, 0]),
            (true, vec![0, 1, 2]),
        ];
        assert_eq!(faces.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn what_cannot_be_drawn_is_reported_with_its_line() {
        let problem = built("\nface a e b", [8, 8]).expect_err("a line");
        assert_eq!(
            (problem.line, &*problem.message),
            (8, "the face has no area")
        );
        let far = "face a:0,0 b:9,0 c:0,1 texture=t";
        let problem = built(far, [8, 8]).expect_err("beside it");
        assert_eq!(
            problem.to_string(),
            "line 7: 9,0 is not on the texture, which is 8x8"
        );
    }

    #[test]
    fn what_would_be_refused_is_known_by_its_number() {
        let faces = "face a b c\nface a e b\nface a:0,0 b:9,0 c:0,1 texture=t\nface b c d";
        let mesh = Mesh::parse(&format!("{POINTS}{faces}")).expect("it is right");
        let size = [8, 8];
        let refused = mesh.refused(&[Skin { number: 0, size }]);
        let numbers: Vec<usize> = refused.iter().map(|(number, _)| *number).collect();
        assert_eq!(numbers, [1, 2]);
        assert!(refused[1].1.contains("9,0 is not on the texture"));
    }

    #[test]
    fn what_is_built_is_valid() {
        let mesh = built("face a:0,0 b:8,0 c:8,8 d:0,8 texture=t", [8, 8]).expect("it is right");
        let space = space::Space {
            meshes: vec![space::Mesh {
                faces: vec![space::Face {
                    texture: Some(0),
                    ..mesh.faces[0].clone()
                }],
                points: mesh.points,
                normals: mesh.normals,
            }],
            textures: vec![space::Texture {
                width: 8,
                height: 8,
                palette: vec![0; 16],
                pixels: vec![0; 64],
            }],
            blanks: 1,
            ..space::Space::default()
        };
        assert!(space.is_valid());
    }
}
