//! What a project's models look like to a machine that has no depth buffer: whether their
//! skins are closed, and how much of them is drawn in the wrong order.

use std::io;
use std::path::Path;

use rivet_compiler::Files as _;
use rivet_mir::space::Mesh;
use rivet_raster::{Order, Standing, order};
use rivet_space::figure::{Figure, Posed};
use rivet_space::{Flaws, Shapes};

use crate::{Problem, Project, Unsaved};

/// A mesh or a figure in a project.
#[derive(Clone, Debug)]
pub struct Model {
    /// Its file, from the project's folder.
    pub path: String,
    /// What it is.
    pub kind: ModelKind,
    /// How many faces it has.
    pub faces: usize,
    /// How it is drawn, seen from all sides, and a figure in all of its poses.
    pub order: Order,
    /// How many of its poses are too large to be seen as a whole, and not in `order`. A mesh
    /// has one.
    pub unseen: usize,
}

/// What a model is.
#[derive(Clone, Debug)]
pub enum ModelKind {
    /// A mesh, and what is wrong with its skin.
    Mesh(Flaws),
    /// A figure.
    Figure {
        /// The files of the parts whose skin is not closed.
        open: Vec<String>,
        /// How many poses it has that are not alike.
        poses: usize,
    },
}

impl Project {
    /// Looks at all meshes and figures in the folder of the project, in the order of their
    /// names, also at those that the game does not use yet.
    ///
    /// # Errors
    ///
    /// The first file that cannot be read, or that is wrong.
    pub fn models(&self) -> Result<Vec<Model>, Problem> {
        let mut paths = Vec::new();
        find(self.root(), "", &mut paths).map_err(|e| Problem::general(e.to_string()))?;
        paths.sort();
        let unsaved = Unsaved::new();
        // The versions of a texture are of the same size, so one machine stands for all.
        let files = self.versioned(self.manifest.targets.first(), &unsaved);
        let read = |path: &str| files.read(path);
        let models = paths.into_iter().map(|path| {
            // Each has shapes of its own: a project may have more models than a game.
            let mut shapes = Shapes::default();
            if is_figure(&path) {
                let (figure, meshes) = shapes.load_figure(&read, &path)?;
                let open = open_parts(&mut shapes, &read, &figure)?;
                self::figure(path, &figure, open, &meshes, &shapes.meshes)
            } else {
                let flaws = shapes.written(&read, &path)?.flaws();
                shapes.load(&read, &path)?;
                Ok(mesh(path, flaws, &shapes.meshes))
            }
        });
        let models: Result<Vec<Model>, String> = models.collect();
        models.map_err(Problem::general)
    }
}

fn is_figure(path: &str) -> bool {
    path.ends_with(".figure")
}

/// Collects the models in and below a folder, but for what is hidden and what was built.
fn find(folder: &Path, name: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in rivet_files::fs::read_dir(folder)? {
        let entry = entry?;
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        if file.starts_with('.') {
            continue;
        }
        let path = format!("{name}{file}");
        if entry.file_type()?.is_dir() {
            if path != "build" {
                find(&entry.path(), &format!("{path}/"), found)?;
            }
        } else if path.ends_with(".mesh") || rivet_space::is_obj(&path) || is_figure(&path) {
            found.push(path);
        }
    }
    Ok(())
}

/// The files of a figure's parts that have open edges, wherever they are.
fn open_parts(
    shapes: &mut Shapes,
    files: rivet_space::Files<'_>,
    figure: &Figure,
) -> Result<Vec<String>, String> {
    let mut paths: Vec<&String> = figure
        .parts
        .iter()
        .filter_map(|p| p.mesh.as_ref())
        .collect();
    paths.sort();
    paths.dedup();
    let mut open = Vec::new();
    for path in paths {
        if !shapes.written(files, path)?.flaws().open.is_empty() {
            open.push(path.clone());
        }
    }
    Ok(open)
}

fn mesh(path: String, flaws: Flaws, meshes: &[Mesh]) -> Model {
    let parts: Vec<Standing<'_>> = meshes
        .iter()
        .map(|mesh| Standing {
            mesh,
            turn: [[4096, 0, 0], [0, 4096, 0], [0, 0, 4096]],
            at: [0.0; 3],
        })
        .collect();
    let order = order(&parts);
    Model {
        path,
        kind: ModelKind::Mesh(flaws),
        faces: meshes.iter().map(|mesh| mesh.faces.len()).sum(),
        order: order.unwrap_or_default(),
        unseen: usize::from(order.is_none()),
    }
}

fn figure(
    path: String,
    figure: &Figure,
    open: Vec<String>,
    numbers: &[Option<usize>],
    meshes: &[Mesh],
) -> Result<Model, String> {
    let mut poses: Vec<Posed> = Vec::new();
    for pose in figure.moves.iter().flat_map(|one| &one.poses) {
        let posed = figure.posed(pose).map_err(|e| format!("`{path}`: {e}"))?;
        if !poses.contains(&posed) {
            poses.push(posed);
        }
    }
    let parts: Vec<Option<&Mesh>> = numbers
        .iter()
        .map(|number| meshes.get((*number)?))
        .collect();
    let mut all = Order::default();
    let mut unseen = 0;
    for posed in &poses {
        let standing = posed.parts.iter().zip(&parts).filter_map(|(stance, mesh)| {
            let stance = stance.as_ref()?;
            Some(Standing {
                mesh: (*mesh)?,
                turn: stance.rows(),
                at: stance.at,
            })
        });
        match order(&standing.collect::<Vec<_>>()) {
            Some(one) => all += one,
            None => unseen += 1,
        }
    }
    Ok(Model {
        path,
        faces: parts.iter().flatten().map(|mesh| mesh.faces.len()).sum(),
        kind: ModelKind::Figure {
            open,
            poses: poses.len(),
        },
        order: all,
        unseen,
    })
}
