//! The text form of a mesh.
//!
//! ```text
//! # A tile that lies on the floor, seen from above.
//! texture stone gfx/stone.png
//!
//! point a  -1 0  1
//! point b   1 0  1
//! point c   1 0 -1
//! point d  -1 0 -1
//!
//! face a:0,0 b:32,0 c:32,32 d:0,32  texture=stone
//! face d c b a  #804020
//! ```
//!
//! `x` is to the right, `y` up and `z` away. A face has three or four corners, clockwise
//! from where it is seen; from behind it is not there. A corner is the name of a point,
//! on a texture followed by `:` and the pixel it lies on, counted from the upper left
//! corner. It may have a colour of its own: `a:#ff0000`, `a:0,0:#ff0000`. A colour at the
//! end is that of all other corners, white if there is none; a texture is tinted by it.
//! `mix=half` and `mix=add` there mix the face with what is behind it.
//!
//! `texture water gfx/water.png 32 32 8` has frames of 32 by 32 pixels, from left to right and
//! then down, and shows each for 8/60 of a second. Corners lie on one frame then.
//!
//! `smooth 60` lets light fall smoothly over edges where faces are turned by no more than so
//! many degrees against each other.
//!
//! Points have names and not numbers so that a new one does not change every face. A
//! `#` before a space, or at the beginning of a line, starts a comment.

pub(crate) mod read;
#[cfg(test)]
mod tests;

use rivet_mir::space::Mix;

use crate::{Draft, Error};

/// A mesh as it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    /// The textures that its faces name.
    pub textures: Vec<Texture>,
    /// The points.
    pub points: Vec<Point>,
    /// The faces.
    pub faces: Vec<Face>,
    /// By how many degrees two faces may be turned against each other for light to be
    /// smooth between them. Without it, that is so where corners have a
    /// [way to look](Corner::normal).
    pub smooth: Option<u8>,
}

/// A texture of a mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    /// What faces call it.
    pub name: String,
    /// The file of its picture, from the project's folder.
    pub path: String,
    /// Its frames, if it moves.
    pub frames: Option<Frames>,
    /// The line it is on.
    pub line: usize,
}

/// The frames of a texture that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frames {
    /// The width and height of each.
    pub size: [u16; 2],
    /// For how many 60ths of a second one is seen.
    pub pace: u8,
}

/// A point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// What faces call it.
    pub name: String,
    /// Where it is, in parts of a [`UNIT`](rivet_mir::space::UNIT).
    pub at: [i16; 3],
}

/// A face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// Three or four.
    pub corners: Vec<Corner>,
    /// Which of the mesh's textures is on it.
    pub texture: Option<usize>,
    /// How it is mixed with what is behind it, if it is.
    pub mix: Option<Mix>,
    /// The line it is on.
    pub line: usize,
}

/// A corner of a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner {
    /// Which of the mesh's points it is.
    pub point: usize,
    /// The pixel of the texture, up to and with its width and height; 0 without one.
    pub place: [u16; 2],
    /// Its colour.
    pub color: [u8; 3],
    /// Where it looks, with 4096 for a length of 1, if the file says so. Light is smooth on a
    /// face whose corners look different ways.
    pub normal: Option<[i16; 3]>,
}

impl Mesh {
    /// Reads the text of a `.mesh` file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Mesh, Error> {
        Draft::parse(text).map(|draft| draft.mesh)
    }
}
