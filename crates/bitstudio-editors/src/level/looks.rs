//! The meshes and pictures of a project, for what is placed in a level.

use std::collections::{BTreeMap, BTreeSet};

use rivet_assets::ThingSpec;
use rivet_mir::space::{Corner, Face, Mesh, Texture, UNIT};
use rivet_space::level::{Piece, Placed, Presence, What};
use rivet_space::{BOARD_HEIGHT, Files, Level, Shapes, Turn};

use super::scene::Body;
use super::{Eye, spot};
use crate::catalog::{Catalog, Shape};

/// The colour of what stands for a thing without a look.
const MARK: [u8; 3] = [0x60, 0xA0, 0xFF];
/// The same for a mesh that cannot be read, or a thing that the code does not have.
const MISSING: [u8; 3] = [0xFF, 0x50, 0x50];

/// What everything looks like.
#[derive(Default)]
pub struct Looks {
    /// The kinds of things in the code.
    pub catalog: Catalog,
    shapes: Shapes,
    /// The number of the mesh in each file, or what is wrong with it.
    meshes: BTreeMap<String, Result<usize, String>>,
    /// The first mesh of each picture, and how many frames it has.
    boards: BTreeMap<Shape, (usize, usize)>,
    /// How each figure first stands.
    figures: BTreeMap<String, Mesh>,
    /// The numbers of the meshes that other levels of the program put somewhere.
    put_elsewhere: BTreeSet<usize>,
    /// What stands for things without a look.
    mark: Mesh,
}

impl Looks {
    /// Reads the meshes of `level` and of the things of `catalog`, and then those with the
    /// other `paths`, as long as there is room.
    pub fn read(files: Files<'_>, catalog: Catalog, level: &Level, paths: &[String]) -> Looks {
        let mut looks = Looks {
            mark: mark(),
            ..Looks::default()
        };
        for line in &level.meshes {
            looks.read_mesh(files, &line.what.path);
        }
        for shape in catalog.shapes() {
            match shape {
                Shape::Mesh(path) => looks.read_mesh(files, path),
                Shape::Figure(path) => looks.read_figure(files, path),
                Shape::Board { path, size, mix } => {
                    if let Ok(count) = looks.shapes.add_boards(files, path, *size, *mix) {
                        let first = looks.shapes.meshes.len() - count;
                        looks.boards.insert(shape.clone(), (first, count));
                    }
                }
            }
        }
        for path in paths {
            looks.read_mesh(files, path);
        }
        looks.catalog = catalog;
        looks
    }

    fn read_mesh(&mut self, files: Files<'_>, path: &str) {
        if !self.meshes.contains_key(path) {
            let read = self.shapes.load(files, path);
            let read = read.and_then(|number| number.ok_or_else(String::new));
            self.meshes.insert(path.to_owned(), read);
        }
    }

    /// Reads a figure. The compiler says what is wrong with one.
    fn read_figure(&mut self, files: Files<'_>, path: &str) {
        let Ok((figure, numbers)) = self.shapes.load_figure(files, path) else {
            return;
        };
        let meshes = numbers
            .iter()
            .map(|number| Some(&self.shapes.meshes[(*number)?]));
        let meshes: Vec<Option<&Mesh>> = meshes.collect();
        if let Ok(still) = figure.still(&meshes) {
            self.figures.insert(path.to_owned(), still);
        }
    }

    /// Notes what the levels in the files `others` put. Those that cannot be read put nothing:
    /// the compiler reports them.
    pub fn read_levels<'a>(&mut self, files: Files<'_>, others: impl Iterator<Item = &'a str>) {
        for path in others {
            let Ok(bytes) = files(path) else { continue };
            if let Ok(level) = Level::parse(&String::from_utf8_lossy(&bytes)) {
                let put = level.pieces().filter_map(|(piece, _)| {
                    let is_seen = piece.presence != Presence::Hidden;
                    let file = level.meshes.get(piece.mesh).filter(|_| is_seen)?;
                    self.meshes.get(&file.what.path)?.as_ref().ok().copied()
                });
                self.put_elsewhere.extend(put);
            }
        }
    }

    /// The meshes that other levels of the program put somewhere.
    pub(super) fn put_elsewhere(&self) -> impl Iterator<Item = &Mesh> {
        let numbers = self.put_elsewhere.iter();
        numbers.filter_map(|number| self.shapes.meshes.get(*number))
    }

    /// The textures on the meshes.
    /// The pictures that are on the meshes.
    pub fn textures(&self) -> &[Texture] {
        &self.shapes.textures
    }

    /// What is wrong with the mesh in a file.
    pub fn problem(&self, path: &str) -> Option<&str> {
        self.meshes.get(path)?.as_ref().err().map(String::as_str)
    }

    /// All that is placed in a level, as `eye` sees it. The first is that of the first line.
    pub fn bodies<'a>(&'a self, level: &Level, eye: &Eye) -> Vec<Body<'a>> {
        let placed = level.placed.iter();
        placed
            .map(|line| self.body(level, &line.what, eye))
            .collect()
    }

    fn body(&self, level: &Level, placed: &Placed, eye: &Eye) -> Body<'_> {
        let mut body = match &placed.what {
            What::Piece(piece) => {
                let file = level.meshes.get(piece.mesh);
                self.piece(file.map_or("", |line| line.what.path.as_str()), piece)
            }
            What::Thing(spec) => self.thing(spec, eye),
        };
        body.at = spot(placed.at);
        body
    }

    /// The mesh in a file as `piece` has it, in the middle of the level.
    pub fn piece(&self, path: &str, piece: &Piece) -> Body<'_> {
        let number = self.meshes.get(path).and_then(|read| read.as_ref().ok());
        let mesh = number.and_then(|number| self.shapes.meshes.get(*number));
        let known = Body {
            turn: Turn::new(piece.turn),
            tint: piece.tint,
            behind: piece.behind,
            is_ground: piece.presence == Presence::Solid,
            is_hidden: piece.presence == Presence::Hidden,
            ..Body::of(mesh.unwrap_or(&self.mark))
        };
        match mesh {
            Some(_) => known,
            None => Body {
                tint: MISSING,
                ..Body::of(&self.mark)
            },
        }
    }

    /// A thing, in the middle of the level.
    pub fn thing(&self, spec: &ThingSpec, eye: &Eye) -> Body<'_> {
        self.shown(spec, eye).unwrap_or_else(|| Body {
            tint: match self.catalog.kind(&spec.kind) {
                Some(_) => MARK,
                None => MISSING,
            },
            is_mark: true,
            ..Body::of(&self.mark)
        })
    }

    fn shown(&self, spec: &ThingSpec, eye: &Eye) -> Option<Body<'_>> {
        let look = self.catalog.look(spec)?;
        Some(match &look.shape {
            Shape::Mesh(path) => {
                let number = self.meshes.get(path)?.as_ref().ok()?;
                Body {
                    turn: Turn::new([look.number as u16, 0, 0]),
                    ..Body::of(self.shapes.meshes.get(*number)?)
                }
            }
            Shape::Figure(path) => Body {
                turn: Turn::new([look.number as u16, 0, 0]),
                ..Body::of(self.figures.get(path)?)
            },
            Shape::Board { .. } => {
                let (first, count) = self.boards.get(&look.shape)?;
                let frame = usize::try_from(look.number).ok()?.checked_rem(*count)?;
                Body {
                    // It faces the camera.
                    turn: eye.turn(),
                    scale: look.high.clamp(0.0, 31.0) / f64::from(BOARD_HEIGHT),
                    is_board: true,
                    ..Body::of(self.shapes.meshes.get(first + frame)?)
                }
            }
        })
    }
}

/// A small body with eight faces, that stands on its place.
fn mark() -> Mesh {
    let side = UNIT as i16 * 3 / 8;
    let points = vec![
        [0, 2 * side, 0],
        [0, 0, 0],
        [side, side, 0],
        [0, side, -side],
        [-side, side, 0],
        [0, side, side],
    ];
    let face = |tip: u16, a: u16, b: u16| {
        let corner = |point| Corner {
            point,
            color: [255; 3],
            place: [0; 2],
        };
        let [a, b] = if tip == 0 { [a, b] } else { [b, a] };
        // All its sides are as steep: 4096 / √3.
        let up = if tip == 0 { 2365 } else { -2365 };
        let away = |axis: usize| {
            let sum = points[usize::from(a)][axis] + points[usize::from(b)][axis];
            sum.signum() * 2365
        };
        Face {
            corners: [tip, a, b].map(corner).to_vec(),
            normal: [away(0), up, away(2)],
            texture: None,
            mix: None,
        }
    };
    let ring = [(2, 3), (3, 4), (4, 5), (5, 2)];
    let faces = [0, 1].into_iter();
    let faces = faces
        .flat_map(|tip| ring.map(|(a, b)| face(tip, a, b)))
        .collect();
    Mesh {
        points,
        faces,
        ..Mesh::default()
    }
}
