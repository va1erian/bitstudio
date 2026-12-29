//! What a 3D program has besides its code: letters, textures and meshes.
//!
//! All machines of 3D projects draw alike, so that what they have in common is here
//! too: the measures, and how much fits in a frame.

mod lack;
mod mix;
mod moving;

use crate::assets::{Assets, Glyphs};

pub use lack::Lack;
pub use mix::Mix;
pub use moving::{MAX_MOVING, Moving, PAINT_STEP, PAINT_WORDS};

/// The unit of a game in those that points are kept in. A mesh reaches 128 units from
/// its middle, and the camera sees 256 units far.
pub const UNIT: i32 = 256;

/// How many depths faces are sorted by.
pub const DEPTHS: usize = 1024;

/// How much farther away each of them is than the one before.
pub const DEPTH: i32 = 0x1_0000 / DEPTHS as i32;

/// By how many depths a mesh can be sorted behind where it is: less than this.
pub const MOST_BEHIND: usize = 64;

/// Edges of faces with a texture are cut in half if the depths of their ends differ by more
/// than one of so many parts of their sum. More of them bend textures less and cost more.
pub const BENDS: i32 = 16;

/// An edge is only cut if one of its ends is nearer than this. What is farther away is small,
/// and so is what is wrong with it.
pub const CLOSE: i32 = 12 * UNIT;

/// The most points of a mesh.
pub const MAX_POINTS: usize = 1024;

/// The most faces of a mesh.
pub const MAX_FACES: usize = 2048;

/// The most textures, and the most levels, of a program.
pub const MAX_COUNT: usize = 256;

/// The most meshes of a program, with the frames of its pictures for boards.
pub const MAX_MESHES: usize = 1024;

/// The longest side of a texture.
pub const MAX_SIDE: u16 = 256;

/// The room for what a frame draws, in words of 32 bits: at least 1,260 faces.
pub const FRAME_WORDS: usize = 16 * 1024;

/// The most words that something drawn takes: a face with a texture and four colours, twice
/// if it is in the fog. What comes when fewer are left is not drawn.
pub const MOST_WORDS: usize = 26;

/// The words of a letter.
pub const LETTER_WORDS: usize = 4;

/// The words of a picture that lies over everything.
pub const PICTURE_WORDS: usize = 7;

/// The most lamps that shine on one mesh.
pub const MOST_LAMPS: usize = 4;

/// The fewest bits that [`Mesh::squares`] leaves out.
const FEWEST: u32 = 3;

/// The part of a colour that leaves a texture as it is.
pub const PLAIN: u8 = 128;

/// All that a 3D program has besides its code. Empty in a 2D one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Space {
    /// The letters.
    pub glyphs: Glyphs,
    /// The textures, in [`Face::texture`] numbering.
    pub textures: Vec<Texture>,
    /// The meshes, in [`HalOp::Mesh`](crate::HalOp::Mesh) numbering.
    pub meshes: Vec<Mesh>,
    /// The meshes of each stage, in [`HalOp::Stage`](crate::HalOp::Stage) numbering, from
    /// the lowest on. The first is there at power on, and those in none always are. A mesh
    /// that is not there is not drawn, and neither is a texture that only such ones have.
    pub stages: Vec<Vec<u16>>,
    /// The textures that move, in [`HalOp::Paint`](crate::HalOp::Paint) numbering.
    pub moving: Vec<Moving>,
    /// How many vertical blanks a picture lasts at least: 1 or 2.
    pub blanks: u8,
}

/// A picture on faces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    /// Its width in pixels, at most [`MAX_SIDE`].
    pub width: u16,
    /// Its height, with the same limit.
    pub height: u16,
    /// Its 16 or 256 colours in the encoding of the machine, of which 0 is not drawn.
    /// Black that is seen is `$8000`. Of the entries of pixels, only the first may be 0.
    pub palette: Vec<u16>,
    /// The entry of each pixel, row by row.
    pub pixels: Vec<u8>,
}

/// A solid shape, or an open one: points and faces between them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    /// `x` to the right, `y` up and `z` away, in parts of a [`UNIT`].
    pub points: Vec<[i16; 3]>,
    /// Where each point looks, with 4096 for a length of 1, if light is to be smooth. What
    /// falls on a point is spread over the faces around it. Empty if there is no such point;
    /// one that takes no light of its own has zeros.
    pub normals: Vec<[i16; 3]>,
    /// The faces. Of those as deep as each other, the first is drawn last.
    pub faces: Vec<Face>,
}

/// A face, seen only from where its corners go clockwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// Three or four.
    pub corners: Vec<Corner>,
    /// Where it looks, with 4096 for a length of 1; zeros if its points say that.
    pub normal: [i16; 3],
    /// Which texture is on it.
    pub texture: Option<u16>,
    /// How it is mixed with what is behind it. Without, it covers that.
    pub mix: Option<Mix>,
}

/// A corner of a face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Corner {
    /// Which point of the mesh it is.
    pub point: u16,
    /// Its colour in full light. On a texture, [`PLAIN`] leaves the colour of the
    /// texture as it is.
    pub color: [u8; 3],
    /// Its place on the texture.
    pub place: [u8; 2],
}

impl Face {
    /// Whether all corners have the same colour.
    pub fn is_plain(&self) -> bool {
        let first = self.corners.first().map(|corner| corner.color);
        self.corners.iter().all(|c| Some(c.color) == first)
    }

    /// The words that it takes in a frame.
    pub fn words(&self) -> usize {
        let count = self.corners.len();
        let colors = if self.is_plain() { 1 } else { count };
        // Without a texture, how it is mixed is said in a word of its own.
        let others = match self.texture {
            Some(_) => count,
            None => usize::from(self.mix.is_some()),
        };
        1 + count + colors + others
    }

    fn is_valid(&self, points: usize, textures: &[Texture]) -> bool {
        let texture = self.texture.map(|number| textures.get(usize::from(number)));
        let inside = |corner: &Corner| match texture {
            None => true,
            Some(None) => false,
            Some(Some(texture)) => {
                let [x, y] = corner.place.map(u16::from);
                x < texture.width && y < texture.height
            }
        };
        let there = |corner: &Corner| usize::from(corner.point) < points;
        matches!(self.corners.len(), 3 | 4) && self.corners.iter().all(|c| there(c) && inside(c))
    }
}

impl Texture {
    /// Whether it has the pixels and colours that it says.
    pub fn is_valid(&self) -> bool {
        let sides = 1..=MAX_SIDE;
        sides.contains(&self.width)
            && sides.contains(&self.height)
            && matches!(self.palette.len(), 16 | 256)
            && self.pixels.len() == usize::from(self.width) * usize::from(self.height)
            && self.pixels.iter().all(|entry| {
                let color = self.palette.get(usize::from(*entry));
                color.is_some_and(|color| *color != 0 || *entry == 0)
            })
    }
}

impl Mesh {
    /// How far the point that is farthest from the middle is, in parts of a [`UNIT`].
    pub fn reach(&self) -> f64 {
        let square = |point: &[i16; 3]| point.map(|n| f64::from(n) * f64::from(n)).iter().sum();
        self.points.iter().map(square).fold(0.0, f64::max).sqrt()
    }

    /// How far each point is from the middle, squared, for the light of lamps: in parts of a
    /// [`UNIT`] squared, without so many of the lowest bits that 15 are left at most. All
    /// machines have to leave out as many, which are the second number.
    pub fn squares(&self) -> (Vec<i16>, u32) {
        let square = |point: &[i16; 3]| point.map(|n| n.unsigned_abs().into()).map(|n: u32| n * n);
        let squares = self.points.iter().map(|p| square(p).iter().sum());
        let squares: Vec<u32> = squares.collect();
        let most = squares.iter().max().copied().unwrap_or_default();
        // `FEWEST` keeps shifts of machines within 32 bits.
        let bits = (u32::BITS - most.leading_zeros()).saturating_sub(15);
        let bits = bits.max(FEWEST);
        (squares.iter().map(|n| (n >> bits) as i16).collect(), bits)
    }

    fn is_valid(&self, textures: &[Texture]) -> bool {
        let points = self.points.len();
        points <= MAX_POINTS
            && (self.normals.is_empty() || self.normals.len() == points)
            && self.faces.len() <= MAX_FACES
            && self
                .faces
                .iter()
                .all(|face| face.is_valid(points, textures))
    }
}

impl Space {
    /// For each mesh whether it is there however the stages change.
    pub fn always_there(&self) -> Vec<bool> {
        let mut there = vec![true; self.meshes.len()];
        for number in self.stages.iter().flatten() {
            there[usize::from(*number)] = false;
        }
        there
    }

    /// For each mesh whether it is there in stage `number`.
    pub fn there_in(&self, number: usize) -> Vec<bool> {
        let mut there = self.always_there();
        for mesh in self.stages.get(number).into_iter().flatten() {
            there[usize::from(*mesh)] = true;
        }
        there
    }

    /// For each texture whether it is there with these `meshes`: if one of them has it, or
    /// none of all. The frames of one that moves are where it is.
    pub fn textures_there(&self, meshes: &[bool]) -> Vec<bool> {
        let on = |mesh: &Mesh| {
            let textures = mesh.faces.iter().filter_map(|face| face.texture);
            let with_frames = textures.flat_map(|texture| {
                let moving = self.moving.iter().filter(move |m| m.texture == texture);
                moving.map(|m| m.frames).chain([texture])
            });
            with_frames.map(usize::from).collect::<Vec<_>>()
        };
        let mut there = vec![true; self.textures.len()];
        for texture in self.meshes.iter().flat_map(on) {
            there[texture] = false;
        }
        let meshes = self.meshes.iter().zip(meshes).filter(|(_, there)| **there);
        for texture in meshes.flat_map(|(mesh, _)| on(mesh)) {
            there[texture] = true;
        }
        there
    }

    /// Whether everything is within its limits and what it names is there. The letters
    /// are not looked at.
    pub fn is_valid(&self) -> bool {
        self.textures.len() <= MAX_COUNT
            && self.meshes.len() <= MAX_MESHES
            && self.textures.iter().all(Texture::is_valid)
            && self.meshes.iter().all(|mesh| mesh.is_valid(&self.textures))
            && self.moving.len() <= MAX_MOVING
            && (self.moving.iter()).all(|moving| moving.grid(&self.textures).is_some())
            && self.stages.len() <= Assets::MAX_STAGES
            && self.stages.iter().all(|stage| self.has_all(stage))
            && matches!(self.blanks, 1 | 2)
    }

    /// Whether these are numbers of meshes, from the lowest on.
    fn has_all(&self, stage: &[u16]) -> bool {
        let last = stage.last().copied().map_or(0, usize::from);
        stage.is_sorted_by(|a, b| a < b) && (stage.is_empty() || last < self.meshes.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(points: &[u16]) -> Face {
        let corner = |point: &u16| Corner {
            point: *point,
            color: [PLAIN; 3],
            place: [3, 3],
        };
        Face {
            corners: points.iter().map(corner).collect(),
            normal: [0, 0, -4096],
            texture: Some(0),
            mix: None,
        }
    }

    fn space(face: Face) -> Space {
        let mesh = Mesh {
            points: vec![[0; 3]; 4],
            faces: vec![face],
            ..Mesh::default()
        };
        let texture = Texture {
            width: 4,
            height: 4,
            palette: vec![1; 16],
            pixels: vec![15; 16],
        };
        Space {
            glyphs: Glyphs::default(),
            textures: vec![texture],
            meshes: vec![mesh],
            stages: Vec::new(),
            moving: Vec::new(),
            blanks: 1,
        }
    }

    #[test]
    fn a_stage_has_its_meshes_and_those_of_none() {
        let mut space = space(face(&[0, 1, 2]));
        let bare = Mesh::default();
        space.meshes.extend([bare.clone(), bare.clone(), bare]);
        space.stages = vec![vec![0, 2], vec![2, 3]];
        assert!(space.is_valid());
        assert_eq!(space.always_there(), [false, true, false, false]);
        assert_eq!(space.there_in(0), [true, true, true, false]);
        assert_eq!(space.there_in(1), [false, true, true, true]);
        assert_eq!(space.textures_there(&space.there_in(0)), [true]);
        assert_eq!(space.textures_there(&space.there_in(1)), [false]);
        // The frames of a texture that moves are where it is.
        let all = space.textures[0].clone();
        space.textures.push(all);
        let moving = Moving {
            texture: 0,
            frames: 1,
            pace: 5,
        };
        space.moving = vec![moving];
        assert!(space.is_valid());
        assert_eq!(space.textures_there(&space.there_in(0)), [true, true]);
        assert_eq!(space.textures_there(&space.there_in(1)), [false, false]);
        for wrong in [vec![4], vec![1, 1], vec![2, 0]] {
            space.stages[1] = wrong;
            assert!(!space.is_valid());
        }
    }

    #[test]
    fn without_a_texture_a_mixed_face_takes_a_word_more() {
        for (texture, more) in [(None, 1), (Some(0), 0)] {
            let bare = Face {
                texture,
                ..face(&[0, 1, 2])
            };
            for mix in Mix::ALL.map(Some) {
                let mixed = Face {
                    mix,
                    ..bare.clone()
                };
                assert_eq!(mixed.words(), bare.words() + more);
                assert_eq!(Mix::numbered(Mix::number(mix)), Some(mix));
            }
        }
        assert_eq!(Mix::numbered(3), None);
    }

    #[test]
    fn a_face_needs_its_points_and_its_texture() {
        assert!(space(face(&[0, 1, 2])).is_valid());
        assert!(space(face(&[0, 1, 2, 3])).is_valid());
        for points in [&[0, 1][..], &[0, 1, 2, 4], &[0, 1, 2, 3, 0]] {
            assert!(!space(face(points)).is_valid(), "{points:?}");
        }
        let mut other = space(face(&[0, 1, 2]));
        other.meshes[0].faces[0].texture = Some(1);
        assert!(!other.is_valid());
        let mut dark = space(face(&[0, 1, 2]));
        dark.meshes[0].normals = vec![[0; 3]; 3];
        assert!(!dark.is_valid());
        let mut beside = space(face(&[0, 1, 2]));
        beside.meshes[0].faces[0].corners[1].place = [4, 0];
        assert!(!beside.is_valid());
    }

    #[test]
    fn a_texture_needs_its_pixels_and_colours() {
        for spoil in [
            |texture: &mut Texture| texture.pixels[3] = 16,
            |texture: &mut Texture| texture.palette.truncate(9),
            |texture: &mut Texture| texture.palette[15] = 0,
            |texture: &mut Texture| texture.width = 5,
            |texture: &mut Texture| (texture.width, texture.height) = (0, 0),
        ] {
            let mut space = space(face(&[0, 1, 2]));
            spoil(&mut space.textures[0]);
            assert!(!space.is_valid());
        }
    }

    #[test]
    fn squares_have_at_most_15_bits() {
        let of = |points: &[[i16; 3]]| {
            let points = points.to_vec();
            Mesh {
                points,
                ..Mesh::default()
            }
            .squares()
        };
        assert_eq!(of(&[]), (vec![], 3));
        assert_eq!(of(&[[0; 3], [4, -4, 2]]), (vec![0, 4], 3));
        assert_eq!(of(&[[i16::MIN; 3], [256, 0, 0]]), (vec![24576, 0], 17));
        assert_eq!(of(&[[512, 0, 0]]), (vec![16384], 4));
    }

    #[test]
    fn a_face_takes_a_word_for_each_thing_about_it() {
        let mut face = face(&[0, 1, 2, 3]);
        assert_eq!(face.words(), 10);
        face.corners[2].color = [1, 2, 3];
        assert_eq!(face.words() * 2, MOST_WORDS);
        face.texture = None;
        face.corners.pop();
        assert_eq!(face.words(), 7);
    }
}
