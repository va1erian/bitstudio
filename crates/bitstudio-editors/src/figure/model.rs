//! A figure with its meshes, and all of its poses worked out.

use rivet_mir::space::Texture;
use rivet_space::figure::{Figure, Move, Posed};
use rivet_space::{Files, Shapes};

use crate::level::{Body, Spot};

/// A figure that can be shown.
pub struct Model {
    figure: Figure,
    shapes: Shapes,
    /// The number of the mesh of each part.
    meshes: Vec<Option<usize>>,
    /// How the parts stand in each pose of each movement.
    poses: Vec<Vec<Posed>>,
}

/// The place that a part turns about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint<'a> {
    /// The name of the part.
    pub name: &'a str,
    /// Where it is.
    pub at: Spot,
    /// Where the part is that it is on.
    pub on: Option<Spot>,
}

impl Model {
    /// Reads the figure in a file of a project, with its meshes and the movements that it
    /// takes from others.
    ///
    /// # Errors
    ///
    /// What the compiler would say too.
    pub fn read(files: Files<'_>, path: &str) -> Result<Model, String> {
        let mut shapes = Shapes::default();
        let (figure, meshes) = shapes.load_figure(files, path)?;
        let posed = |one: &Move| one.poses.iter().map(|pose| figure.posed(pose)).collect();
        let poses: Result<Vec<Vec<Posed>>, String> = figure.moves.iter().map(posed).collect();
        let poses = poses.map_err(|problem| format!("`{path}`: {problem}"))?;
        Ok(Model {
            figure,
            shapes,
            meshes,
            poses,
        })
    }

    /// Its movements, of which there is at least one.
    pub fn moves(&self) -> &[Move] {
        &self.figure.moves
    }

    /// How many parts it has.
    pub fn parts(&self) -> usize {
        self.figure.parts.len()
    }

    /// How many faces its parts have together.
    pub fn faces(&self) -> usize {
        let meshes = self.meshes.iter().flatten();
        let faces = meshes.map(|number| self.shapes.meshes[*number].faces.len());
        faces.sum()
    }

    /// Whether it is only bones, which other figures take movements from.
    pub fn is_bare(&self) -> bool {
        self.meshes.iter().all(Option::is_none)
    }

    /// The pictures that are on its meshes.
    pub fn textures(&self) -> &[Texture] {
        &self.shapes.textures
    }

    /// What there is to see of it in a pose of a movement.
    pub fn bodies(&self, movement: usize, pose: usize) -> Vec<Body<'_>> {
        let parts = self.poses[movement][pose].parts.iter().zip(&self.meshes);
        let body = parts.filter_map(|(stance, mesh)| {
            let stance = stance.as_ref()?;
            let mesh = &self.shapes.meshes[(*mesh)?];
            Some(Body::standing(mesh, stance.at, stance.turn))
        });
        body.collect()
    }

    /// Where its parts turn, for those that are there in a pose.
    pub fn joints(&self, movement: usize, pose: usize) -> Vec<Joint<'_>> {
        let stances = &self.poses[movement][pose].parts;
        let at = |part: usize| stances[part].as_ref().map(|stance| stance.at);
        let parts = self.figure.parts.iter().enumerate();
        let joint = parts.filter_map(|(number, part)| {
            Some(Joint {
                name: &part.name,
                at: at(number)?,
                on: part.on.and_then(at),
            })
        });
        joint.collect()
    }

    /// The middle of all that a movement goes through, and how far that reaches.
    pub fn around(&self, movement: usize) -> (Spot, f64) {
        let mut ends: Option<(Spot, Spot)> = None;
        let mut take = |spot: Spot| {
            let (low, high) = ends.get_or_insert((spot, spot));
            for axis in 0..3 {
                low[axis] = low[axis].min(spot[axis]);
                high[axis] = high[axis].max(spot[axis]);
            }
        };
        for pose in 0..self.poses[movement].len() {
            let bodies = self.bodies(movement, pose);
            bodies
                .iter()
                .flat_map(Body::edges)
                .flatten()
                .for_each(&mut take);
            let joints = self.joints(movement, pose);
            joints.iter().map(|joint| joint.at).for_each(&mut take);
        }
        let (low, high) = ends.unwrap_or_default();
        let half = [0, 1, 2].map(|axis| (high[axis] - low[axis]) / 2.0);
        let middle = [0, 1, 2].map(|axis| low[axis] + half[axis]);
        (
            middle,
            half.iter().map(|side| side * side).sum::<f64>().sqrt(),
        )
    }
}
