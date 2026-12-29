//! Everything the window shows: the editor, the pictures on the mesh and the camera.

use std::path::PathBuf;

use rivet_mir::space::{self, Texture};
use rivet_raster::Picture;
use rivet_space::{Mesh, Shapes, Skin, Turn};
use xui_core::image::Image;

use super::file::MeshFile;
use super::grip::Grip;
use super::sheet::{Sheet, picture_of};
use crate::figure::{Orbit, floor};
use crate::level::{Body, View};
use crate::mesh::{Editor, Place, Sight, look, spot};
use crate::project::{pictures, read_inside};
use crate::widgets::Screen;

/// What is wrong with the faces of a mesh, by their numbers.
#[derive(Default)]
pub(super) struct Flaws {
    /// Edges at which no other face goes on: a face and the place of the edge in it.
    pub open: Vec<[usize; 2]>,
    /// Faces that go through each other.
    pub crossing: Vec<[usize; 2]>,
    /// Faces that cannot be drawn, and why.
    pub refused: Vec<(usize, String)>,
    /// Why there is no smooth light although the mesh asks for it.
    pub flat: Option<String>,
}

pub(super) struct State {
    root: PathBuf,
    pub editor: Editor,
    /// The pictures of the project that can be put on faces.
    pub pictures: Vec<String>,
    textures: Vec<Texture>,
    /// Those of the mesh among them, and what is wrong with each that is not there.
    skins: Vec<Result<Skin, String>>,
    /// The textures of the mesh when they were read.
    known: Vec<rivet_space::Texture>,
    /// The picture under the corners of the faces that are chosen, with the number of the
    /// texture that it is of.
    pub sheet: Option<(usize, Image)>,
    /// Where that is on its canvas, as it was last painted.
    pub laid: Sheet,
    /// The size of the canvas with the colours.
    pub swatches: [i32; 2],
    /// The mesh as the machines draw it.
    shown: space::Mesh,
    pub flaws: Flaws,
    floor: Option<space::Mesh>,
    pub orbit: Orbit,
    /// The canvas.
    pub screen: Screen,
    /// Whether one sees what is behind the faces.
    pub through: bool,
    /// Where the pointer is on the canvas.
    pub hover: Option<[i32; 2]>,
    pub(super) grip: Option<Grip>,
    /// Changes whenever the mesh or what is chosen of it does.
    pub revision: u64,
    /// Changes when the fields must show something else than was typed.
    pub fields: u64,
    /// A problem to show in the status bar.
    pub message: Option<String>,
}

impl State {
    pub(super) fn new(file: &MeshFile) -> State {
        let mut state = State {
            root: file.root.clone(),
            editor: Editor::new(file.draft.clone()),
            pictures: Vec::new(),
            textures: Vec::new(),
            skins: Vec::new(),
            known: Vec::new(),
            sheet: None,
            laid: Sheet::default(),
            swatches: [1; 2],
            shown: space::Mesh::default(),
            flaws: Flaws::default(),
            floor: Some(floor()),
            orbit: Orbit::new(),
            screen: Screen::default(),
            through: false,
            hover: None,
            grip: None,
            revision: 1,
            fields: 1,
            message: None,
        };
        state.reload();
        state.show();
        state
    }

    /// Reads the pictures of the project.
    pub(super) fn reload(&mut self) {
        self.pictures = pictures(&self.root);
        self.read_textures();
        self.touch();
    }

    /// Reads the pictures that the mesh names, which another program may have changed.
    pub(super) fn read_textures(&mut self) {
        let root = self.root.clone();
        let read = move |path: &str| read_inside(&root, path);
        let mesh = self.editor.mesh();
        let mut shapes = Shapes::default();
        self.skins = shapes.skins(&read, mesh);
        self.known = mesh.textures.clone();
        self.textures = shapes.textures;
        let sizes = self.skins.iter();
        self.editor.sizes = sizes.map(|skin| Some(skin.as_ref().ok()?.size)).collect();
        self.sheet = None;
    }

    /// The width and height of a picture of the project.
    pub(super) fn size_of(&self, path: &str) -> Result<[u16; 2], String> {
        let bytes = read_inside(&self.root, path)?;
        let texture = rivet_assets::texture(&bytes).map_err(|problem| problem.to_string())?;
        Ok([texture.width, texture.height])
    }

    /// Something else is to be shown, in the fields too.
    pub(super) fn touch(&mut self) {
        self.redraw();
        self.fields += 1;
    }

    /// Something else is to be shown, but the fields stay as they are typed.
    pub(super) fn redraw(&mut self) {
        let is_known = |mesh: &Mesh, known: &[rivet_space::Texture]| {
            let same = |(a, b): (&rivet_space::Texture, &rivet_space::Texture)| {
                (&a.path, a.frames) == (&b.path, b.frames)
            };
            mesh.textures.len() == known.len() && mesh.textures.iter().zip(known).all(same)
        };
        if !is_known(self.editor.mesh(), &self.known) {
            self.read_textures();
        }
        let skins = self.skins.iter().map(|skin| skin.as_ref().ok().copied());
        let skins: Vec<Option<Skin>> = skins.collect();
        let mesh = self.editor.mesh();
        let look = look(mesh, &skins);
        self.shown = look.mesh;
        // Each face is held against each other, which takes too long to do with every pixel.
        if !self.is_held() {
            self.flaws.open = mesh.open_edges();
            self.flaws.crossing = mesh.crossings();
        }
        self.flaws.refused = look.refused;
        self.flaws.flat = look.flat;
        self.follow_sheet();
        self.revision += 1;
    }

    /// Shows the picture that the chosen faces are on.
    fn follow_sheet(&mut self) {
        let number = self.editor.sheet();
        if self.sheet.as_ref().map(|(known, _)| *known) == number {
            return;
        }
        let skin = |number: usize| self.skins.get(number)?.as_ref().ok();
        let texture = |number| self.textures.get(usize::from(skin(number)?.number));
        self.sheet = number.and_then(|number| Some((number, picture_of(texture(number)?)?)));
    }

    /// Whether a drag goes on.
    pub(super) fn is_held(&self) -> bool {
        self.grip.is_some() || self.editor.is_holding()
    }

    /// Ends a drag, for example because something else changes the mesh.
    pub(super) fn let_go(&mut self) {
        self.grip = None;
        self.editor.let_go();
    }

    /// Ends what the pointer is doing on the canvas, as it is not over it any more.
    pub(super) fn rest(&mut self) {
        self.let_go();
        self.hover = None;
        self.touch();
    }

    /// Whether the floor is shown.
    pub(super) fn has_floor(&self) -> bool {
        self.floor.is_some()
    }

    /// Does something to the mesh, and says what is in its way.
    pub(super) fn does(&mut self, change: impl FnOnce(&mut Editor) -> Result<(), String>) {
        self.let_go();
        self.message = change(&mut self.editor).err();
        self.touch();
    }

    pub(super) fn show_floor(&mut self, shown: bool) {
        self.floor = shown.then(floor);
        self.revision += 1;
    }

    /// What the camera shows.
    pub(super) fn view(&self) -> View {
        self.screen.view(self.orbit.eye())
    }

    /// The mesh before the camera.
    pub(super) fn sight(&self) -> Sight<'_> {
        Sight::new(self.editor.mesh(), self.view(), self.through)
    }

    pub(super) fn picture(&self, view: &View) -> Picture {
        let mut bodies: Vec<Body<'_>> = self.floor.iter().map(Body::floor).collect();
        bodies.push(Body::standing(&self.shown, [0.0; 3], Turn::new([0; 3])));
        self.orbit.draw(view, &bodies, &self.textures)
    }

    /// Looks at what is chosen, or at all of the mesh.
    pub(super) fn show(&mut self) {
        let points = self.editor.mesh().points.iter().map(|point| point.at);
        let ends = self.editor.bounds();
        let ends = ends.or_else(|| crate::mesh::bounds(points));
        let [low, high] = ends.unwrap_or([[-128, 0, -128], [128, 256, 128]]).map(spot);
        let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0);
        let reach: f64 = (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum();
        self.orbit.show(middle, (reach.sqrt() / 2.0).max(0.25));
        self.revision += 1;
    }

    /// Moves what is chosen by so many steps to the right, up and away.
    pub(super) fn nudge(&mut self, steps: [i32; 3]) {
        self.let_go();
        self.editor.nudge(steps, &self.orbit.eye());
        self.touch();
    }

    /// The sizes and the middle of what is chosen, in parts of a unit.
    pub(super) fn extent(&self) -> Option<([f64; 3], [f64; 3])> {
        let [low, high]: [Place; 2] = self.editor.bounds()?;
        let (low, high) = (low.map(f64::from), high.map(f64::from));
        let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0);
        Some((middle, [0, 1, 2].map(|axis| high[axis] - low[axis])))
    }

    /// What is wrong with the mesh, in the fewest words.
    pub(super) fn problem(&self) -> String {
        let broken = self.skins.iter().find_map(|skin| skin.as_ref().err());
        if let Some(problem) = broken {
            return problem.clone();
        }
        let of_face = |(face, why): &(usize, String)| format!("face {}: {why}", face + 1);
        if let Some(problem) = self.flaws.refused.first() {
            return of_face(problem);
        }
        if let Some(problem) = &self.flaws.flat {
            return problem.clone();
        }
        let count = |count: usize, one: &str, many: &str| match count {
            0 => None,
            1 => Some(format!("1 {one}")),
            _ => Some(format!("{count} {many}")),
        };
        let (open, crossing) = (self.flaws.open.len(), self.flaws.crossing.len());
        let parts = [
            count(open, "open edge", "open edges"),
            count(
                crossing,
                "face goes through another",
                "pairs of faces go through each other",
            ),
        ];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        parts.join(", ")
    }
}
