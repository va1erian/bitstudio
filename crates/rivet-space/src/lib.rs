//! Reads the meshes and levels of 3D projects and makes them ready for the machines.
//!
//! [`Mesh::parse`] reads the text of a `.mesh` file, and [`Obj`] an OBJ file of another
//! program. [`Mesh::build`] turns either into what programs hold, once the sizes of its
//! textures are known. [`Shapes`] does all of that for the files of a project.
//! [`Level::parse`] reads a `.level` file, and [`Level::to_text`] writes
//! it again; a [`Draft`] does so for a mesh that is changed. A problem is an [`Error`] with its line.

mod board;
mod build;
mod draft;
pub mod figure;
mod imported;
pub mod level;
mod mesh;
mod note;
mod obj;
mod shapes;
mod skin;
mod smooth;
mod text;
pub mod touch;
mod turn;

pub use board::{BOARD_HEIGHT, Frame, board};
pub use build::Skin;
pub use draft::Draft;
pub use imported::is_obj;
pub use level::Level;
pub use mesh::{Corner, Face, Frames, Mesh, Point, Texture};
pub use obj::{Library, Material, Obj};
pub use shapes::{Files, Shapes};
pub use skin::Flaws;
pub use text::is_name;
pub use touch::Touch;
pub use turn::Turn;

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
