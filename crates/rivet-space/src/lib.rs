//! Reads the meshes of 3D projects and makes them ready for the machines.
//!
//! [`Mesh::parse`] reads the text of a `.mesh` file, and [`Mesh::build`] turns it into
//! what programs hold, once the sizes of its textures are known. A problem is an
//! [`Error`] with its line.

mod build;
mod mesh;

pub use build::Skin;
pub use mesh::{Corner, Face, Mesh, Point, Texture};

/// What is wrong with a file, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The line, counted from 1.
    pub line: usize,
    /// A sentence for the person who wrote it.
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for Error {}
