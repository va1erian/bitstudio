//! The levels of a 3D project, `let YARD = level("levels/yard.level");`: their meshes, their
//! light, and the floors and walls that one touches, in tables of the library.
//!
//! The things of a level are lowered with those of maps, in `things`. What the library makes
//! of the tables is in `prelude/space/levels.rv` and `prelude/space/touch.rv`.

use std::collections::HashMap;

use rivet_mir::Kind;
use rivet_mir::space::MAX_COUNT;
use rivet_space::level::{Light, MAX_SIGHT, PARTS, Piece, Presence};
use rivet_space::touch::{Floor, Grid, Solid, Wall};
use rivet_space::{Level, Touch, Turn};

use crate::context::{Checked, Context, Reported, Symbol};
use crate::declared::Declared;
use crate::growing::Growing;
use crate::lines::Lines;
use crate::meshes::Meshes;
use crate::program::MAX_ENTRIES;
use crate::things::fix;
use crate::types::{ONE, Type};
use crate::{Files, PRELUDE_FILE, assets};

/// The tables of the library. The first three have as many entries for each level as their
/// functions below fill in; `__TURNS` has nine for each way that a mesh is turned, and
/// `__FLOOR_CORNER_X` and `_Z` have four for each floor.
const TABLES: [(&str, Type); 30] = [
    ("__LEVEL_PARTS", Type::U16),
    ("__LEVEL_SIZES", Type::Fix),
    ("__LEVEL_COLORS", Type::Color),
    ("__PIECE_MESH", Type::Mesh),
    // What it is from `__PIECE_BEYOND` on, ahead of the camera.
    ("__PIECE_FAR", Type::Mesh),
    ("__PIECE_BEYOND", Type::Fix),
    ("__PIECE_X", Type::Fix),
    ("__PIECE_Y", Type::Fix),
    ("__PIECE_Z", Type::Fix),
    // Where its turn is in the next table, which has those that are alike once.
    ("__PIECE_TURN", Type::U16),
    ("__TURNS", Type::I16),
    ("__PIECE_TINT", Type::Color),
    ("__PIECE_BEHIND", Type::U16),
    // Which of `Context::switches` it is of, counted from 1, or 0.
    ("__PIECE_SWITCH", Type::U8),
    ("__FLOOR_CORNER_X", Type::I16),
    ("__FLOOR_CORNER_Z", Type::I16),
    ("__FLOOR_RISE_X", Type::Fix),
    ("__FLOOR_RISE_Z", Type::Fix),
    ("__FLOOR_HIGH", Type::Fix),
    ("__FLOOR_SWITCH", Type::U8),
    ("__WALL_X", Type::Fix),
    ("__WALL_Z", Type::Fix),
    ("__WALL_ALONG_X", Type::Fix),
    ("__WALL_ALONG_Z", Type::Fix),
    ("__WALL_LONG", Type::Fix),
    ("__WALL_LOW", Type::Fix),
    ("__WALL_HIGH", Type::Fix),
    ("__WALL_SWITCH", Type::U8),
    // Where the floors of a square begin, and where its walls do. The next square begins
    // where they end.
    ("__SQUARES", Type::U16),
    ("__SQUARE_HAS", Type::U16),
];

/// The most floors and walls that there is room for: a floor has four corners.
const MOST_FLOORS: usize = MAX_ENTRIES / 4;
const MOST_WALLS: usize = MAX_ENTRIES;

/// The most names of meshes, whose numbers are bytes.
const MOST_SWITCHES: usize = 255;

/// What is loaded so far.
pub struct Levels {
    count: usize,
    tables: Growing,
    /// Where each turn is in `__TURNS`.
    turns: HashMap<[u16; 3], i32>,
}

impl Levels {
    pub fn new() -> Levels {
        Levels {
            count: 0,
            tables: Growing::new(Kind::Space, &TABLES),
            turns: HashMap::new(),
        }
    }

    /// Loads the file of a declaration, and says which meshes it has. Its name exists even
    /// when the file has a problem.
    pub fn declare<'a>(
        &mut self,
        cx: &mut Context<'a>,
        files: &dyn Files,
        asset: Declared<'a>,
        meshes: &mut Meshes,
    ) -> Vec<usize> {
        let _ = asset.typed(cx, Type::Level);
        let symbol = Symbol::number(Type::Level, self.count as i32);
        cx.declare(&asset.variable.name, symbol);
        self.load(cx, files, &asset, meshes).unwrap_or_else(|_| {
            cx.lacks_a_level = true;
            Vec::new()
        })
    }

    fn load<'a>(
        &mut self,
        cx: &mut Context<'a>,
        files: &dyn Files,
        asset: &Declared<'a>,
        meshes: &mut Meshes,
    ) -> Checked<Vec<usize>> {
        let path = asset.file(cx)?;
        if self.count == MAX_COUNT {
            let message = format!("a program has at most {MAX_COUNT} levels");
            return cx.error(path.span, message);
        }
        let bytes = assets::read(cx, files, &path)?;
        self.count += 1;
        let text = String::from_utf8_lossy(&bytes);
        let lines = Lines::new(&path.text, &text);
        let level = Level::parse(&text).map_err(|problem| {
            cx.error_at(lines.at(problem.line), problem.message);
            Reported
        })?;
        let numbers = self.add(cx, files, &level, meshes, &lines);
        self.tables.filled(path.span);
        Ok(numbers)
    }

    fn add(
        &mut self,
        cx: &mut Context<'_>,
        files: &dyn Files,
        level: &Level,
        meshes: &mut Meshes,
        lines: &Lines,
    ) -> Vec<usize> {
        // Each with the one that it is far away, if it is another.
        let mut numbers = Vec::new();
        for line in &level.meshes {
            let mut load = |path: &str| {
                meshes.load(files, path).unwrap_or_else(|message| {
                    cx.error_at(lines.at(line.number().unwrap_or_default()), message);
                    None
                })
            };
            let near = load(&line.what.path);
            let far = line.what.far.as_ref();
            let far = far.and_then(|far| Some((load(&far.path)?, fix(far.from))));
            numbers.push((near, far));
        }
        let first = self.tables.len("__PIECE_MESH");
        let mut touch = Touch::default();
        for (piece, line) in level.pieces() {
            let place = lines.at(line.number().unwrap_or_default());
            let switch = switch(cx, piece.name.as_deref()).unwrap_or_else(|message| {
                cx.error_at(place.clone(), message);
                0
            });
            // A mesh with a problem was reported already.
            let Some(&(Some(number), far)) = numbers.get(piece.mesh) else {
                continue;
            };
            let at = line.what.at;
            if piece.presence != Presence::Hidden {
                self.piece(cx, piece, number, at.map(fix));
                self.tables.push("__PIECE_SWITCH", switch);
                let (far, beyond) = far.unwrap_or((number, fix(MAX_SIGHT)));
                self.tables.push("__PIECE_FAR", far as i32);
                self.tables.push("__PIECE_BEYOND", beyond);
            }
            let solid = Solid {
                mesh: &meshes.shapes.meshes[number],
                turn: piece.turn,
                at,
            };
            if piece.presence != Presence::Ghost
                && let Err(message) = self.solid(&mut touch, &solid, switch)
            {
                cx.error_at(place.clone(), message);
            }
            // A small file can have a million of them, which would take long to sort.
            if let Some(what) = too_many(&touch) {
                let message = format!("with this, the level has more than {what}");
                cx.error_at(place, message);
                touch = Touch::default();
                break;
            }
        }
        touch.sort();
        let end = self.tables.len("__PIECE_MESH");
        let squares = self.tables.len("__SQUARES");
        // Once a table is too large, there will be no program.
        if !self.tables.is_too_large() {
            self.touch(&touch);
        }
        self.look(cx, level, &touch.grid);
        let Grid { shift, size, .. } = touch.grid;
        let [across, along] = size;
        let parts = [first, end, squares, shift as i32, across, along];
        self.tables.extend("__LEVEL_PARTS", parts);
        let numbers = numbers.into_iter();
        let numbers = numbers.flat_map(|(near, far)| [near, far.map(|(far, _)| far)]);
        numbers.flatten().collect()
    }

    /// Adds the floors and walls of a mesh, which keep their order, and whose name they have.
    fn solid(&mut self, touch: &mut Touch, solid: &Solid<'_>, switch: i32) -> Result<(), String> {
        let count = |touch: &Touch| [touch.floors.len(), touch.walls.len()];
        let known = count(touch);
        touch.add(solid)?;
        let new = count(touch).into_iter().zip(known);
        for (table, (now, before)) in ["__FLOOR_SWITCH", "__WALL_SWITCH"].into_iter().zip(new) {
            self.tables
                .extend(table, std::iter::repeat_n(switch, now - before));
        }
        Ok(())
    }

    /// The light, the fog and the backdrop, and where the grid begins.
    fn look(&mut self, cx: &Context<'_>, level: &Level, grid: &Grid) {
        // Without a way light comes from nowhere, and what is in the shade keeps its colours.
        let light = level.light().unwrap_or(Light {
            way: [0; 3],
            color: [0; 3],
            shade: [255; 3],
        });
        self.tables.extend("__LEVEL_SIZES", light.way.map(fix));
        self.tables.extend("__LEVEL_SIZES", level.fog().map(fix));
        let corner = grid.corner.map(|units| units * ONE);
        self.tables.extend("__LEVEL_SIZES", corner);
        let colors = [light.color, light.shade, level.backdrop()];
        let colors = colors.map(|color| cx.target.color(color).into());
        self.tables.extend("__LEVEL_COLORS", colors);
    }

    fn piece(&mut self, cx: &Context<'_>, piece: &Piece, mesh: usize, [x, y, z]: [i32; 3]) {
        // In quarters of a unit, as machines sort.
        let behind = piece.behind * 4 / PARTS;
        let turn = self.turn(piece.turn);
        for (table, value) in [
            ("__PIECE_MESH", mesh as i32),
            ("__PIECE_X", x),
            ("__PIECE_Y", y),
            ("__PIECE_Z", z),
            ("__PIECE_TINT", cx.target.color(piece.tint).into()),
            ("__PIECE_BEHIND", behind),
            ("__PIECE_TURN", turn),
        ] {
            self.tables.push(table, value);
        }
    }

    /// Where a turn is in the table of all.
    fn turn(&mut self, turn: [u16; 3]) -> i32 {
        *self.turns.entry(turn).or_insert_with(|| {
            let first = self.tables.len("__TURNS");
            let rows = Turn::new(turn).rows();
            let parts = rows.into_iter().flatten().map(i32::from);
            self.tables.extend("__TURNS", parts);
            first
        })
    }

    fn touch(&mut self, touch: &Touch) {
        let floors = self.tables.len("__FLOOR_HIGH");
        let walls = self.tables.len("__WALL_X");
        for Floor {
            corners,
            rise,
            high,
        } in &touch.floors
        {
            let part = |axis: usize| corners.map(|corner| corner[axis].into());
            self.tables.extend("__FLOOR_CORNER_X", part(0));
            self.tables.extend("__FLOOR_CORNER_Z", part(1));
            self.tables.push("__FLOOR_RISE_X", rise[0]);
            self.tables.push("__FLOOR_RISE_Z", rise[1]);
            self.tables.push("__FLOOR_HIGH", *high);
        }
        for Wall {
            from,
            along,
            long,
            tall,
        } in &touch.walls
        {
            for (table, value) in [
                ("__WALL_X", from[0]),
                ("__WALL_Z", from[1]),
                ("__WALL_ALONG_X", along[0]),
                ("__WALL_ALONG_Z", along[1]),
                ("__WALL_LONG", *long),
                ("__WALL_LOW", tall[0]),
                ("__WALL_HIGH", tall[1]),
            ] {
                self.tables.push(table, value);
            }
        }
        for cell in &touch.grid.cells {
            for (numbers, first) in [(&cell.floors, floors), (&cell.walls, walls)] {
                let begin = self.tables.len("__SQUARE_HAS");
                self.tables.push("__SQUARES", begin);
                let numbers = numbers.iter().map(|number| i32::from(*number) + first);
                self.tables.extend("__SQUARE_HAS", numbers);
            }
        }
        let end = self.tables.len("__SQUARE_HAS");
        self.tables.push("__SQUARES", end);
    }

    /// Declares the tables, whether there are any levels, and which of so many meshes they
    /// put somewhere. A program without a mesh has one that is not there.
    pub fn finish(self, cx: &mut Context<'_>, meshes: usize) {
        let any = Symbol::number(Type::Bool, (self.count > 0).into());
        cx.symbols.insert("__HAS_LEVELS", (any, PRELUDE_FILE));
        // One more, for the meshes without a name.
        let switches = Symbol::number(Type::U16, cx.switches.len() as i32 + 1);
        cx.symbols.insert("__SWITCHES", (switches, PRELUDE_FILE));
        let mut is_put = vec![0; meshes.max(1)];
        let [near, far] = ["__PIECE_MESH", "__PIECE_FAR"].map(|table| self.tables.of(table));
        for mesh in near.iter().chain(far) {
            is_put[*mesh as usize] = 1;
        }
        let has_far = Symbol::number(Type::Bool, (near != far).into());
        cx.symbols.insert("__HAS_FAR", (has_far, PRELUDE_FILE));
        let len = is_put.len() as u16;
        let table = cx.table("__IS_PUT".into(), Type::Bool.mir(), is_put);
        let entry = (Symbol::table(Type::Bool, table, len), PRELUDE_FILE);
        cx.symbols.insert("__IS_PUT", entry);
        self.tables.declare(cx);
    }
}

/// What there are more of than a program has room for.
fn too_many(touch: &Touch) -> Option<String> {
    if touch.floors.len() > MOST_FLOORS {
        return Some(format!("{MOST_FLOORS} floors"));
    }
    (touch.walls.len() > MOST_WALLS).then(|| format!("{MOST_WALLS} walls"))
}

/// The number of a mesh's name, which all levels share, or 0 if it has none.
fn switch(cx: &mut Context<'_>, name: Option<&str>) -> Result<i32, String> {
    let Some(name) = name else {
        return Ok(0);
    };
    let known = cx.switches.iter().position(|known| known == name);
    let place = known.unwrap_or(cx.switches.len());
    if place == MOST_SWITCHES {
        return Err(format!(
            "the levels of a program have at most {MOST_SWITCHES} names of meshes"
        ));
    }
    if known.is_none() {
        cx.switches.push(name.to_owned());
    }
    Ok(place as i32 + 1)
}
