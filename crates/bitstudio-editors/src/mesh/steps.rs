//! What one does to what is chosen: each is one step of the history.

use std::collections::BTreeMap;

use rivet_mir::space::Mix;
use rivet_space::{Draft, Mesh};

use super::chosen::edge;
use super::editor::middle;
use super::shape::{self, Solid};
use super::{Chosen, Editor, Numbers, nearest, ways};
use crate::level::Eye;

/// How far a face goes out that is extruded without snapping, in parts of a unit.
const OUT: i16 = 64;

impl Editor {
    /// Does something to what is chosen as one step, and chooses what comes of it.
    ///
    /// # Errors
    ///
    /// Why that cannot be done; then all stays as it was.
    fn step(
        &mut self,
        does: impl FnOnce(&mut Draft, &Chosen) -> Result<Chosen, String>,
    ) -> Result<(), String> {
        self.let_go();
        let mut draft = self.document.now().clone();
        let chosen = does(&mut draft, self.chosen())?;
        self.change(None, |now| *now = draft);
        self.document.choose(chosen);
        Ok(())
    }

    /// Changes the mesh. A texture that somebody tried and that no face has any more is gone.
    pub(super) fn change(&mut self, run: Option<&str>, change: impl FnOnce(&mut Draft)) {
        self.document.change(run, |draft| {
            change(draft);
            draft.drop_new_textures();
        });
    }

    /// Adds a body in the middle, which stands on the ground.
    ///
    /// # Errors
    ///
    /// There is no room for more.
    pub fn add(&mut self, solid: Solid) -> Result<(), String> {
        let paint = self.paint;
        self.step(|draft, _| solid.add(draft, paint))
    }

    /// Pulls the faces or edges that are chosen out, so that new faces are at their sides.
    ///
    /// # Errors
    ///
    /// None are chosen that could, or there is no room.
    pub fn extrude(&mut self) -> Result<(), String> {
        let out = f64::from(if self.snap == 0 { OUT } else { self.snap });
        let sizes = self.sizes.clone();
        self.step(|draft, chosen| match chosen {
            Chosen::Faces(faces) => shape::extrude_faces(draft, faces, out, &sizes),
            Chosen::Edges(edges) => shape::extrude_edges(draft, edges, out, &sizes),
            Chosen::Points(_) => Err("choose faces or edges to extrude".to_owned()),
        })
    }

    /// Cuts through the edges that are chosen and all faces around the mesh from there, or
    /// a face between two of its points.
    ///
    /// # Errors
    ///
    /// Nothing is chosen that could be cut, or there is no room.
    pub fn cut(&mut self) -> Result<(), String> {
        self.step(|draft, chosen| match chosen {
            Chosen::Edges(edges) => shape::cut_through(draft, edges),
            Chosen::Points(points) => shape::cut_between(draft, points),
            Chosen::Faces(_) => {
                Err("choose an edge to cut around the mesh, or two points of a face".to_owned())
            }
        })
    }

    /// Makes one point of all that are chosen, in their middle.
    ///
    /// # Errors
    ///
    /// There are not two.
    pub fn join(&mut self) -> Result<(), String> {
        let Some([low, high]) = self.bounds() else {
            return Err("choose points to join".to_owned());
        };
        let at = nearest([0, 1, 2].map(|axis| middle(low[axis], high[axis])));
        self.step(|draft, chosen| {
            let points = chosen.points(draft.mesh());
            if points.len() < 2 {
                return Err("choose two or more points to join".to_owned());
            }
            let one = draft.join(&points, at);
            Ok(Chosen::Points(one.into_iter().collect()))
        })
    }

    /// Makes a face of three or four points, which looks as those beside it do, or else to
    /// the camera.
    ///
    /// # Errors
    ///
    /// There are not as many, or there is no room.
    pub fn fill(&mut self, eye: &Eye) -> Result<(), String> {
        let (from, paint) = (eye.at, self.paint);
        self.step(|draft, chosen| {
            let points = chosen.points(draft.mesh());
            shape::fill(draft, &points, from, paint)
        })
    }

    /// Adds what the faces that are chosen look like in a mirror at `x` 0, or all of them if
    /// none are chosen.
    ///
    /// # Errors
    ///
    /// There is no room.
    pub fn mirror(&mut self) -> Result<(), String> {
        self.step(|draft, chosen| {
            let mut faces = chosen.faces(draft.mesh());
            if chosen.is_empty() {
                faces = (0..draft.mesh().faces.len()).collect();
            }
            shape::mirror(draft, &faces)
        })
    }

    /// Lets the faces that are chosen look the other way.
    ///
    /// # Errors
    ///
    /// None are chosen.
    pub fn flip(&mut self) -> Result<(), String> {
        self.on_faces(None, |draft, face| {
            let face = draft.face_mut(face);
            shape::turn_over(face);
            for corner in &mut face.corners {
                corner.normal = corner.normal.map(|way| way.map(|part| -part));
            }
        })
    }

    /// Takes away what is chosen, and the faces that need it.
    pub fn remove(&mut self) {
        self.let_go();
        let chosen = self.chosen().clone();
        let none = Chosen::none(chosen.kind());
        self.change(None, |draft| match chosen {
            Chosen::Points(points) => draft.remove_points(&points),
            Chosen::Faces(faces) => draft.remove_faces(&faces),
            Chosen::Edges(edges) => {
                let faces = draft.mesh().faces.iter().enumerate();
                let has_one = |face| ways(face).any(|way| edges.contains(&edge(way)));
                let gone = faces.filter(|(_, face)| has_one(face));
                let gone: Numbers = gone.map(|(number, _)| number).collect();
                draft.remove_faces(&gone);
            }
        });
        self.document.choose(none);
    }

    /// Changes each face that is chosen. Changes in a row with the same name are one step.
    fn on_faces(
        &mut self,
        run: Option<&str>,
        does: impl Fn(&mut Draft, usize),
    ) -> Result<(), String> {
        self.let_go();
        let faces = self.chosen().faces(self.mesh());
        if faces.is_empty() {
            return Err("choose a face first".to_owned());
        }
        self.change(run, |draft| {
            for face in faces {
                does(draft, face);
            }
        });
        Ok(())
    }

    /// Gives what is chosen the colour, which new faces have from now on, too.
    pub fn set_paint(&mut self, paint: [u8; 3]) {
        self.let_go();
        self.paint = paint;
        let corners = self.chosen().corners(self.mesh());
        self.document.change(Some("paint"), |draft| {
            for [face, corner] in corners {
                draft.face_mut(face).corners[corner].color = paint;
            }
        });
    }

    /// Mixes the faces that are chosen with what is behind them, or not.
    ///
    /// # Errors
    ///
    /// None are chosen.
    pub fn set_mix(&mut self, mix: Option<Mix>) -> Result<(), String> {
        self.on_faces(None, |draft, face| draft.face_mut(face).mix = mix)
    }

    /// Takes the texture off the faces that are chosen.
    ///
    /// # Errors
    ///
    /// None are chosen.
    pub fn take_texture(&mut self) -> Result<(), String> {
        self.on_faces(None, |draft, face| {
            let face = draft.face_mut(face);
            face.texture = None;
            for corner in &mut face.corners {
                corner.place = [0; 2];
            }
        })
    }

    /// Lays the faces that are chosen on the picture at `path`, which is as large as `size`.
    ///
    /// # Errors
    ///
    /// None are chosen, or a file cannot name the picture.
    pub fn put_texture(&mut self, path: &str, size: [u16; 2]) -> Result<(), String> {
        let faces = self.chosen().faces(self.mesh());
        if faces.is_empty() {
            return Err("choose a face for the texture first".to_owned());
        }
        let sizes = self.sizes.clone();
        self.step(|draft, chosen| {
            let (texture, size) = match moving(draft.mesh(), path, &sizes) {
                Some(moving) => moving,
                None => (draft.texture(path)?, size),
            };
            for face in &faces {
                let face = draft.face_mut(*face);
                // Colours tint a picture. One that was not on a texture starts as it is.
                if face.texture.is_none() {
                    face.corners.iter_mut().for_each(|c| c.color = [0xFF; 3]);
                }
                face.texture = Some(texture);
            }
            shape::lay(draft, &faces, size, None);
            Ok(chosen.clone())
        })
    }

    /// Lays the faces that are chosen anew on the textures that they have.
    ///
    /// # Errors
    ///
    /// None with a texture that can be read are chosen.
    pub fn lay_anew(&mut self) -> Result<(), String> {
        let sizes = self.sizes.clone();
        self.step(|draft, chosen| {
            let mut sheets: BTreeMap<usize, Numbers> = BTreeMap::new();
            for face in chosen.faces(draft.mesh()) {
                if let Some(texture) = draft.mesh().faces[face].texture {
                    sheets.entry(texture).or_default().insert(face);
                }
            }
            let size = |texture: usize| sizes.get(texture).copied().flatten();
            let sheets = sheets.into_iter();
            let sheets: Vec<_> = sheets.filter_map(|(n, f)| Some((size(n)?, f))).collect();
            if sheets.is_empty() {
                return Err("choose faces with a texture first".to_owned());
            }
            for (size, faces) in sheets {
                shape::lay(draft, &faces, size, None);
            }
            Ok(chosen.clone())
        })
    }

    /// Lets light be smooth over edges that are bent by no more than so many degrees.
    pub fn set_smooth(&mut self, degrees: Option<u8>) {
        self.let_go();
        self.document
            .change(Some("smooth"), |draft| draft.set_smooth(degrees));
    }
}

/// The texture of a mesh that has the picture at `path` with frames, and the size of one, if
/// there is no other with that picture.
fn moving(mesh: &Mesh, path: &str, sizes: &[Option<[u16; 2]>]) -> Option<(usize, [u16; 2])> {
    let textures = mesh.textures.iter().enumerate();
    let mut there = textures.filter(|(_, texture)| texture.path == path);
    if there.clone().any(|(_, texture)| texture.frames.is_none()) {
        return None;
    }
    there.find_map(|(number, _)| Some((number, (*sizes.get(number)?)?)))
}
