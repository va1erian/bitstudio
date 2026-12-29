//! Changes that an editor makes to a mesh. Lines that it does not touch stay as they are.

use std::collections::{BTreeSet, HashSet};

use rivet_mir::space::{MAX_FACES, MAX_POINTS};

use super::Draft;
use crate::note::Note;
use crate::text::free_name;
use crate::{Face, Point, Texture};

/// Which of the points or faces, by their place in the mesh.
type Numbers = BTreeSet<usize>;

impl Draft {
    /// Adds points and gives their numbers.
    ///
    /// # Errors
    ///
    /// If a mesh cannot have so many; then it stays as it is.
    pub fn add_points(&mut self, places: &[[i16; 3]]) -> Result<Vec<usize>, String> {
        let count = self.mesh.points.len();
        if count + places.len() > MAX_POINTS {
            return Err(format!("a mesh has at most {MAX_POINTS} points"));
        }
        let known: HashSet<&str> = self.mesh.points.iter().map(|p| p.name.as_str()).collect();
        let names = (count + 1..).map(|number| format!("p{number}"));
        let names = names.filter(|name| !known.contains(name.as_str()));
        let new = places.iter().zip(names);
        let new: Vec<Point> = new.map(|(at, name)| Point { name, at: *at }).collect();
        self.mesh.points.extend(new);
        self.points.resize(count + places.len(), Note::default());
        Ok((count..count + places.len()).collect())
    }

    /// Moves a point.
    pub fn move_point(&mut self, point: usize, at: [i16; 3]) {
        self.mesh.points[point].at = at;
    }

    /// Adds faces of three or four points each, no two of them the same, and gives their
    /// numbers.
    ///
    /// # Errors
    ///
    /// If a mesh cannot have so many; then it stays as it is.
    pub fn add_faces(&mut self, faces: Vec<Face>) -> Result<Numbers, String> {
        let (count, all) = (self.faces.len(), self.faces.len() + faces.len());
        if all > MAX_FACES {
            return Err(format!("a mesh has at most {MAX_FACES} faces"));
        }
        let new = faces.into_iter().map(|face| Face { line: 0, ..face });
        self.mesh.faces.extend(new);
        self.faces.resize(all, Note::default());
        Ok((count..all).collect())
    }

    /// The face with this number, to be changed. It keeps three or four corners at different
    /// points of the mesh.
    pub fn face_mut(&mut self, face: usize) -> &mut Face {
        &mut self.mesh.faces[face]
    }

    /// Takes faces away, and the points that only they had.
    pub fn remove_faces(&mut self, gone: &Numbers) {
        let points = self.points_only_of(gone);
        self.drop_faces(gone);
        self.drop_points(&points);
    }

    fn points_only_of(&self, faces: &Numbers) -> Numbers {
        let (mut theirs, mut others) = (Numbers::new(), Numbers::new());
        for (number, face) in self.mesh.faces.iter().enumerate() {
            let is_theirs = faces.contains(&number);
            let points = if is_theirs { &mut theirs } else { &mut others };
            points.extend(face.corners.iter().map(|corner| corner.point));
        }
        theirs.difference(&others).copied().collect()
    }

    /// Takes points away, and the faces that have one of them. Their other points stay.
    pub fn remove_points(&mut self, gone: &Numbers) {
        let faces = self.mesh.faces.iter().enumerate();
        let has_one = |face: &Face| face.corners.iter().any(|c| gone.contains(&c.point));
        let faces = faces.filter(|(_, face)| has_one(face));
        self.drop_faces(&faces.map(|(number, _)| number).collect());
        self.drop_points(gone);
    }

    /// Makes one of several points, which is at `at` then. Faces with several of them have
    /// fewer corners after that, and are gone if they have less than three, or if opposite
    /// corners meet: such a face lies on itself. Gives the number of the point.
    pub fn join(&mut self, points: &Numbers, at: [i16; 3]) -> Option<usize> {
        let first = *points.first()?;
        let mut flat = Numbers::new();
        for (number, face) in self.mesh.faces.iter_mut().enumerate() {
            let joins = |corner: usize| {
                let corner = face.corners.get(corner);
                corner.is_some_and(|corner| points.contains(&corner.point))
            };
            let is_folded = joins(0) && joins(2) || joins(1) && joins(3);
            let mut is_there = false;
            face.corners.retain_mut(|corner| {
                if !points.contains(&corner.point) {
                    return true;
                }
                corner.point = first;
                !std::mem::replace(&mut is_there, true)
            });
            if face.corners.len() < 3 || is_folded {
                flat.insert(number);
            }
        }
        self.move_point(first, at);
        let mut gone = self.points_only_of(&flat);
        gone.extend(points);
        gone.remove(&first);
        self.drop_faces(&flat);
        self.drop_points(&gone);
        Some(first - gone.range(..first).count())
    }

    /// Which of the mesh's textures the picture at `path` is: the one without frames if there
    /// are several. It gets a name if it is not there yet.
    ///
    /// # Errors
    ///
    /// The path has a space, which a line of the file cannot have in it.
    pub fn texture(&mut self, path: &str) -> Result<usize, String> {
        if path.contains(char::is_whitespace) {
            return Err(format!(
                "`{path}` has a space in its name; rename the picture to use it in a mesh"
            ));
        }
        let known = self.mesh.textures.iter().enumerate();
        let known = known.filter(|(_, texture)| texture.path == path);
        let found = known.min_by_key(|(_, texture)| texture.frames.is_some());
        let found = found.map(|(number, _)| number);
        Ok(found.unwrap_or_else(|| {
            let textures = &self.mesh.textures;
            let is_free = |name: &str| textures.iter().all(|texture| texture.name != name);
            let name = free_name(path, "picture", is_free);
            self.mesh.textures.push(Texture {
                name,
                path: path.to_owned(),
                frames: None,
                line: 0,
            });
            self.textures.push(Note::default());
            self.mesh.textures.len() - 1
        }))
    }

    /// Takes the textures away that [`texture`](Draft::texture) added and no face has. Those
    /// that somebody wrote into the file stay.
    pub fn drop_new_textures(&mut self) {
        let faces = self.mesh.faces.iter();
        let used: Numbers = faces.filter_map(|face| face.texture).collect();
        let notes = self.textures.iter().enumerate();
        let new = notes.filter(|(number, note)| note.number == 0 && !used.contains(number));
        let gone: Numbers = new.map(|(number, _)| number).collect();
        drop(&mut self.mesh.textures, &gone);
        drop(&mut self.textures, &gone);
        for texture in self
            .mesh
            .faces
            .iter_mut()
            .filter_map(|f| f.texture.as_mut())
        {
            *texture -= gone.range(..*texture).count();
        }
    }

    /// By how many degrees faces may be turned against each other for light to be smooth.
    pub fn set_smooth(&mut self, degrees: Option<u8>) {
        self.mesh.smooth = degrees.map(|degrees| degrees.min(180));
        if degrees.is_none() {
            let note = std::mem::take(&mut self.smooth);
            self.loose.extend(orphan(note));
        }
    }

    fn drop_faces(&mut self, gone: &Numbers) {
        drop(&mut self.mesh.faces, gone);
        let notes = drop(&mut self.faces, gone);
        self.loose.extend(notes.into_iter().filter_map(orphan));
    }

    /// Takes points away that no face has.
    fn drop_points(&mut self, gone: &Numbers) {
        if gone.is_empty() {
            return;
        }
        drop(&mut self.mesh.points, gone);
        let notes = drop(&mut self.points, gone);
        self.loose.extend(notes.into_iter().filter_map(orphan));
        for corner in self.mesh.faces.iter_mut().flat_map(|f| &mut f.corners) {
            corner.point -= gone.range(..corner.point).count();
        }
    }
}

/// Takes some out of a list, and gives them.
fn drop<T>(list: &mut Vec<T>, gone: &Numbers) -> Vec<T> {
    let mut number = 0;
    list.extract_if(.., |_| {
        number += 1;
        gone.contains(&(number - 1))
    })
    .collect()
}

/// What stays of a line that goes: its comments above, which may be about more than it.
fn orphan(note: Note) -> Option<Note> {
    let says_something = note.above.iter().any(|line| !line.trim().is_empty());
    says_something.then_some(note)
}
