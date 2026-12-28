//! Everything the level view shows: the editor, the meshes and the camera.

use std::path::PathBuf;

use rivet_assets::ThingSpec;
use rivet_space::Level;
use rivet_space::level::{MeshFile, Piece, Place, Placed};

use super::file::LevelFile;
use super::grip::Grip;
use crate::catalog::Catalog;
use crate::level::{Body, Budget, Editor, Eye, Looks, Next, Shot, Spot, Stock, Tool, View, spot};
use crate::project::{meshes, read_inside, sources};

/// The largest picture that is drawn. A larger view shows it enlarged, with the pixels that
/// the machines have.
const MOST: [i32; 2] = [640, 480];

/// How high over the ground one looks down on all of it.
const HIGH: f64 = 30.0;

/// How far something is turned with a key: an eighth of a full turn.
const EIGHTH: u16 = 0x2000;

pub(super) struct State {
    pub root: PathBuf,
    /// The file of the level.
    path: PathBuf,
    pub editor: Editor,
    pub looks: Looks,
    /// What can be put in the level, in the order of the list.
    pub stock: Vec<Stock>,
    pub eye: Eye,
    /// The size of the canvas in pixels.
    pub size: [i32; 2],
    pub fog: bool,
    pub grid: bool,
    /// Whether the edges of a game's picture are shown.
    pub frame: bool,
    /// Where the pointer is on the canvas.
    pub hover: Option<[i32; 2]>,
    pub(super) grip: Option<Grip>,
    pub budget: Budget,
    /// Changes whenever the picture is stale.
    pub revision: u64,
    /// Changes when the fields must show something else than was typed.
    pub fields: u64,
    /// A problem to show in the status bar.
    pub message: Option<String>,
}

impl State {
    pub(super) fn new(file: &LevelFile) -> State {
        let mut state = State {
            root: file.root.clone(),
            path: file.path.clone(),
            editor: Editor::new(file.level.clone()),
            looks: Looks::default(),
            stock: Vec::new(),
            eye: Eye::new(),
            size: MOST,
            fog: true,
            grid: true,
            frame: true,
            hover: None,
            grip: None,
            budget: Budget::default(),
            revision: 1,
            fields: 1,
            message: None,
        };
        state.reload();
        state
    }

    /// Reads the code, the meshes and the pictures of the project.
    pub(super) fn reload(&mut self) {
        let mut paths = meshes(&self.root);
        paths.retain(|path| MeshFile::can_have(path));
        let catalog = Catalog::read(&sources(&self.root));
        let things = catalog.kinds().iter();
        let things: Vec<Stock> = things
            .map(|kind| Stock::Thing(ThingSpec::new(kind.name.as_str())))
            .collect();
        let root = self.root.clone();
        let read = move |path: &str| read_inside(&root, path);
        // This level is as it is here, not as it was saved.
        let is_other = |path: &&str| self.root.join(path) != self.path;
        let levels: Vec<String> = catalog
            .levels()
            .filter(is_other)
            .map(str::to_owned)
            .collect();
        self.looks = Looks::read(&read, catalog, self.editor.document.level(), &paths);
        let others = levels.iter().map(String::as_str);
        self.looks.read_levels(&read, others);
        let piece = Piece::new(0);
        let mesh = |path| Stock::Mesh {
            path,
            piece: piece.clone(),
        };
        self.stock = paths.into_iter().map(mesh).chain(things).collect();
        if self.editor.next.is_none() {
            let stock = self.stock.first().cloned();
            self.editor.next = stock.map(|stock| Next { stock, lift: 0 });
        }
        self.touch();
    }

    /// Something else is to be shown, in the fields too.
    pub(super) fn touch(&mut self) {
        self.revision += 1;
        self.fields += 1;
    }

    pub(super) fn level(&self) -> &Level {
        self.editor.document.level()
    }

    /// How many pixels of the canvas are one of the picture.
    pub(super) fn zoom(&self) -> i32 {
        let times = |axis: usize| (self.size[axis] + MOST[axis] - 1) / MOST[axis];
        times(0).max(times(1)).max(1)
    }

    /// What the camera shows.
    pub(super) fn view(&self) -> View {
        let zoom = self.zoom();
        let [width, height] = self.size.map(|side| (side + zoom - 1) / zoom);
        View::new(self.eye, width.max(1) as u32, height.max(1) as u32)
    }

    /// The pixel of the picture under one of the canvas.
    pub(super) fn pixel(&self, at: [i32; 2]) -> [f64; 2] {
        at.map(|part| (f64::from(part) + 0.5) / f64::from(self.zoom()))
    }

    /// All that is in the level, as the camera sees it.
    pub(super) fn bodies(&self) -> Vec<Body<'_>> {
        self.looks.bodies(self.level(), &self.eye)
    }

    pub(super) fn shot(&self) -> Shot<'_> {
        Shot {
            level: self.level(),
            looks: &self.looks,
        }
    }

    /// What a click would put in the level, and where.
    pub(super) fn ghost(&self) -> Option<Body<'_>> {
        let hover = self.hover.filter(|_| self.editor.tool == Tool::Place)?;
        if self.grip.is_some() {
            return None;
        }
        let at = self.landing(hover)?;
        let mut body = match &self.editor.next.as_ref()?.stock {
            Stock::Mesh { path, piece } => self.looks.piece(path, piece),
            Stock::Thing(spec) => self.looks.thing(spec, &self.eye),
        };
        body.at = spot(at);
        Some(body)
    }

    fn landing(&self, at: [i32; 2]) -> Option<Place> {
        let ray = self.view().ray(self.pixel(at));
        self.editor.landing(&ray, &self.bodies())
    }

    /// Puts the next thing where the pointer is.
    pub(super) fn put(&mut self, at: [i32; 2]) {
        let Some(place) = self.landing(at) else {
            return;
        };
        self.message = self.editor.put(place).err();
        self.touch();
    }

    pub(super) fn set_tool(&mut self, tool: Tool) {
        self.let_go();
        if tool == Tool::Place {
            // The fields are about the next one from now on, and so are the keys.
            self.editor.select(None);
        }
        self.editor.tool = tool;
        self.touch();
    }

    /// Ends a drag, for example because something else changes the level.
    pub(super) fn let_go(&mut self) {
        self.grip = None;
        self.editor.let_go();
    }

    pub(super) fn step_back(&mut self, redo: bool) {
        self.let_go();
        self.editor.step(redo);
        self.touch();
    }

    /// What is placed next is what is in this row of the list.
    pub(super) fn choose_stock(&mut self, row: usize) {
        if let Some(stock) = self.stock.get(row).cloned() {
            self.editor.next = Some(Next { stock, lift: 0 });
            self.set_tool(Tool::Place);
        }
    }

    /// How often what is in a row of the list is in the level.
    pub(super) fn count(&self, stock: &Stock) -> usize {
        let level = self.level();
        match stock {
            Stock::Thing(spec) => {
                let things = level.things();
                things.filter(|(other, _)| other.kind == spec.kind).count()
            }
            Stock::Mesh { path, .. } => {
                let file = |piece: &Piece| level.meshes.get(piece.mesh);
                let is_it = |piece| file(piece).is_some_and(|line| line.what.path == *path);
                level.pieces().filter(|(piece, _)| is_it(piece)).count()
            }
        }
    }

    /// The row of the list with what the fields show.
    pub(super) fn stock_row(&self) -> Option<usize> {
        let path = self.editor.piece().map(|(path, _)| path);
        let kind = self.editor.spec().map(|spec| spec.kind.as_str());
        self.stock.iter().position(|stock| match stock {
            Stock::Mesh { path: known, .. } => Some(known.as_str()) == path,
            Stock::Thing(spec) => Some(spec.kind.as_str()) == kind,
        })
    }

    /// Moves what is chosen by so many steps to the right, up and away, as the camera sees
    /// it, or without a choice the camera itself.
    pub(super) fn nudge(&mut self, [right, up, away]: [i32; 3]) {
        if self.editor.selected().is_none() && self.editor.tool != Tool::Place {
            self.go([right, up, away]);
            return;
        }
        let quarter = (u32::from(self.eye.yaw) + 0x2000) >> 14 & 3;
        let (x, z) = match quarter {
            0 => (right, away),
            1 => (away, -right),
            2 => (-right, -away),
            _ => (-away, right),
        };
        self.editor.nudge([x, up, z]);
        self.touch();
    }

    /// Walks with the camera.
    pub(super) fn go(&mut self, steps: [i32; 3]) {
        self.eye.walk(steps.map(f64::from));
        self.revision += 1;
    }

    /// Turns what is in the fields to the next eighth of a full turn.
    pub(super) fn turn(&mut self) {
        self.editor.change_piece("turn", |piece| {
            let yaw = piece.turn[0];
            piece.turn[0] = (yaw - yaw % EIGHTH).wrapping_add(EIGHTH);
        });
        self.touch();
    }

    /// Looks at what is chosen, or at all of the level.
    pub(super) fn show(&mut self) {
        if let Some((middle, reach)) = self.around() {
            self.eye.show(middle, reach);
        }
        self.revision += 1;
    }

    /// Looks down on the same.
    pub(super) fn look_down(&mut self) {
        let chosen = self.editor.selected().is_some();
        let (middle, reach) = self.around().unwrap_or_default();
        let high = if chosen { 0.0 } else { reach * 2.4 };
        self.eye.look_down_on(middle, high.clamp(HIGH, 200.0));
        self.revision += 1;
    }

    /// The middle of what is chosen, or of the whole level, and how far it reaches.
    fn around(&self) -> Option<(Spot, f64)> {
        let bodies = self.bodies();
        if let Some(index) = self.editor.selected() {
            return Some(bodies.get(index)?.middle());
        }
        let corners = bodies.iter().flat_map(Body::edges).flatten();
        let (low, high) = corners.fold(None, |ends, corner| {
            let (low, high) = ends.unwrap_or((corner, corner));
            let both = |a: Spot, pick: fn(f64, f64) -> f64| {
                [0, 1, 2].map(|axis| pick(a[axis], corner[axis]))
            };
            Some((both(low, f64::min), both(high, f64::max)))
        })?;
        let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0);
        let sides = [0, 2].map(|axis| (high[axis] - low[axis]) / 2.0);
        Some((middle, sides[0].max(sides[1])))
    }

    /// Chooses what a line of the level is about, and looks at it.
    pub(super) fn choose(&mut self, index: usize) {
        self.set_tool(Tool::Choose);
        self.editor.select(Some(index));
        self.show();
        self.touch();
    }

    /// Counts how full the list of faces is.
    pub(super) fn count_faces(&mut self) {
        self.budget = self.shot().budget(self.eye, &self.bodies());
    }

    /// What is wrong with what the fields show.
    pub(super) fn problem(&self) -> Option<String> {
        if let Some((path, _)) = self.editor.piece() {
            return self.looks.problem(path).map(str::to_owned);
        }
        self.looks.catalog.problem(self.editor.spec()?)
    }
}

/// What a line of a level file is about: its position in the level.
pub(super) fn placed_on(level: &Level, line: usize) -> Option<usize> {
    level
        .placed
        .iter()
        .position(|one| one.number() == Some(line))
}

/// Where in `level` something is that is the same as `other`.
pub(super) fn same(level: &Level, other: &Placed) -> Option<usize> {
    level.placed.iter().position(|line| line.what == *other)
}
