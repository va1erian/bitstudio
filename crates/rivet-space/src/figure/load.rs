//! A figure of a project, with the meshes of its parts and the movements of other files.

use super::Figure;
use crate::Error;
use crate::shapes::{Files, Shapes};

impl Shapes {
    /// Reads the figure in a file, and loads the meshes of its parts. Beside it is the number
    /// of the mesh of each part, or nothing for one that is only a place, or whose problem was
    /// given to somebody else already.
    ///
    /// # Errors
    ///
    /// What is wrong with it.
    pub fn load_figure(
        &mut self,
        files: Files<'_>,
        path: &str,
    ) -> Result<(Figure, Vec<Option<usize>>), String> {
        let mut figure = read(files, path)?;
        let at = |line: usize, message: String| format!("`{path}`, {}", Error { line, message });
        let others = std::mem::take(&mut figure.others);
        for (other, line) in &others {
            let taken = read(files, other).and_then(|other| figure.take_moves(&other));
            taken.map_err(|message| at(*line, message))?;
        }
        // Without one of its own, it needs one of theirs. What those take is not among them.
        if let (true, Some((other, line))) = (figure.moves.is_empty(), others.last()) {
            let message = format!("the figure has no movement, and `{other}` has none of its own");
            return Err(at(*line, message));
        }
        let mut meshes = Vec::with_capacity(figure.parts.len());
        for part in &figure.parts {
            let number = match &part.mesh {
                Some(mesh) => self.load(files, mesh),
                None => Ok(None),
            };
            meshes.push(number.map_err(|message| at(part.line, message))?);
        }
        Ok((figure, meshes))
    }
}

fn read(files: Files<'_>, path: &str) -> Result<Figure, String> {
    let bytes = files(path).map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
    let figure = Figure::parse(&String::from_utf8_lossy(&bytes));
    figure.map_err(|problem| format!("`{path}`, {problem}"))
}
