//! A `.mesh` file while somebody changes it.

mod change;
#[cfg(test)]
mod tests;
mod write;

use crate::mesh::read::{Names, said};
use crate::note::Note;
use crate::text::split_comment;
use crate::{Error, Mesh};

/// A mesh with what its file has around it. Comments stay with the line below them, and lines
/// that nobody changed are written as they were read, where they were.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub(crate) mesh: Mesh,
    /// One for each texture of the mesh, in the same order.
    textures: Vec<Note>,
    /// One for each point.
    points: Vec<Note>,
    /// One for each face.
    faces: Vec<Note>,
    smooth: Note,
    /// The comments whose line is gone.
    loose: Vec<Note>,
    /// The comments below the last line.
    end: Vec<String>,
}

impl Draft {
    /// Reads the text of a `.mesh` file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Draft, Error> {
        let mut draft = Draft::default();
        let mut names = Names::default();
        // Comments and blank lines that wait for the line they stand above.
        let mut above = Vec::new();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let number = index + 1;
            let content = split_comment(line).0;
            if content.is_empty() {
                above.push(line.to_owned());
                continue;
            }
            let read = said(content, &names)
                .and_then(|said| draft.mesh.add(said, number, &mut names))
                .map_err(|message| Error {
                    line: number,
                    message,
                });
            read?;
            draft.note(Note {
                above: std::mem::take(&mut above),
                written: line.to_owned(),
                number,
            });
        }
        if draft.is_empty() {
            // What one adds to a file of comments goes below them.
            draft.loose.push(Note {
                above,
                ..Note::default()
            });
        } else {
            draft.end = above;
        }
        Ok(draft)
    }

    /// Keeps the note of what the mesh got last.
    fn note(&mut self, note: Note) {
        let mesh = &self.mesh;
        if self.textures.len() < mesh.textures.len() {
            self.textures.push(note);
        } else if self.points.len() < mesh.points.len() {
            self.points.push(note);
        } else if self.faces.len() < mesh.faces.len() {
            self.faces.push(note);
        } else {
            self.smooth = note;
        }
    }

    fn is_empty(&self) -> bool {
        self.mesh == Mesh::default()
    }

    /// The mesh as it is now. Lines of the file that are new have the number 0 in it.
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }
}
