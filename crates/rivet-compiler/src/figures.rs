//! The figures of a 3D project, `let HERO = figure("models/hero.figure");`: their parts, and
//! their movements in tables of the library.
//!
//! How every part of a pose is turned is worked out here, so that a game only looks it up.
//! Poses, turns and places that are alike are in the tables once. What the library makes of
//! them is in `prelude/space/figures.rv`.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use rivet_mir::Kind;
use rivet_mir::space::UNIT;
use rivet_space::figure::{Figure, Move, Posed};

use crate::context::{Checked, Context, Symbol};
use crate::declared::Declared;
use crate::growing::Growing;
use crate::meshes::Meshes;
use crate::space::reach;
use crate::types::{ONE, Type};
use crate::{Files, PRELUDE_FILE};

/// The tables of the library.
const TABLES: [(&str, Type); 15] = [
    // Where the parts of a figure begin, and where they end.
    ("__FIGURE_PARTS", Type::U16),
    // How far any of it gets from its middle.
    ("__FIGURE_REACH", Type::Fix),
    // For each figure, the movement that it begins with, and the one of each name.
    ("__FIGURE_MOVES", Type::U16),
    // For each name of a movement, whether it is `once` for any figure that has it.
    ("__NAME_ONCE", Type::Bool),
    ("__PART_MESH", Type::Mesh),
    ("__PART_NAME", Type::U8),
    // The first pose of a movement, and the last.
    ("__MOVE_FIRST", Type::U16),
    ("__MOVE_LAST", Type::U16),
    ("__MOVE_ONCE", Type::Bool),
    // The tick of its movement at which a pose ends, and where its stances begin.
    ("__POSE_ENDS", Type::U16),
    ("__POSE_STANCES", Type::U16),
    // How each part stands in it: which turn, or `NONE`, and which place.
    ("__STANCE_TURN", Type::U16),
    ("__STANCE_PLACE", Type::U16),
    ("__TURNS", Type::I16),
    ("__PLACES", Type::Fix),
];

/// In place of a mesh for a part that is only a place, of a turn for one that is left out,
/// and of a movement that a figure lacks.
const NONE: i32 = 0xFFFF;

/// The most names of movements, and of parts, whose numbers are bytes.
const MOST_NAMES: usize = 255;

/// The names that the figures of a program share. The number of one is its place, counted
/// from 1.
#[derive(Default)]
pub struct Names {
    pub movements: Vec<String>,
    pub parts: Vec<String>,
    /// Whether the file of a figure could not be read, so that names may be missing.
    pub lacks_some: bool,
}

/// What is loaded so far.
pub struct Figures {
    tables: Growing,
    /// Of each figure, the movement it begins with, and its movements by the number of
    /// their names.
    moves: Vec<(i32, HashMap<usize, i32>)>,
    /// The numbers of the names that are `once` for any of them.
    once: HashSet<usize>,
    stances: Known<Vec<[i32; 2]>>,
    turns: Known<Vec<i32>>,
    places: Known<Vec<i32>>,
}

/// Where what is in a table already is.
type Known<T> = HashMap<T, i32>;

impl Figures {
    pub fn new() -> Figures {
        Figures {
            tables: Growing::new(Kind::Space, &TABLES),
            moves: Vec::new(),
            once: HashSet::new(),
            stances: Known::new(),
            turns: Known::new(),
            places: Known::new(),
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
        let _ = asset.typed(cx, Type::Figure);
        let symbol = Symbol::number(Type::Figure, self.moves.len() as i32);
        cx.declare(&asset.variable.name, symbol);
        self.load(cx, files, &asset, meshes).unwrap_or_else(|_| {
            cx.figures.lacks_some = true;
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
        let added = meshes.load_figure(files, &path.text).and_then(|loaded| {
            let (figure, numbers) = loaded;
            self.add(&mut cx.figures, &figure, &numbers, meshes)
                .map_err(|message| format!("`{}`, {message}", path.text))?;
            Ok(numbers.into_iter().flatten().collect())
        });
        self.tables.filled(path.span);
        added.or_else(|message| cx.error(path.span, message))
    }

    /// Adds a figure whose parts have the meshes with these numbers.
    fn add(
        &mut self,
        names: &mut Names,
        figure: &Figure,
        numbers: &[Option<usize>],
        meshes: &Meshes,
    ) -> Result<(), String> {
        let first = self.tables.len("__PART_MESH");
        for (part, number) in figure.parts.iter().zip(numbers) {
            let name = name(&mut names.parts, &part.name)?;
            self.tables.push("__PART_NAME", name as i32);
            let mesh = number.map_or(NONE, |number| number as i32);
            self.tables.push("__PART_MESH", mesh);
        }
        let end = self.tables.len("__PART_MESH");
        self.tables.extend("__FIGURE_PARTS", [first, end]);
        let meshes = numbers.iter().map(|number| {
            let mesh = &meshes.shapes.meshes[(*number)?];
            Some(f64::from(reach(mesh)) / f64::from(ONE))
        });
        let reaches: Vec<f64> = meshes.map(Option::unwrap_or_default).collect();
        let begins = self.tables.len("__MOVE_FIRST");
        let mut farthest: f64 = 0.0;
        let mut moves = HashMap::new();
        for one in &figure.moves {
            let number = self.tables.len("__MOVE_FIRST");
            let name = name(&mut names.movements, &one.name)?;
            moves.insert(name, number);
            if one.once {
                self.once.insert(name);
            }
            let far = self.movement(figure, one, &reaches);
            let far = far.map_err(|message| format!("line {}: {message}", one.line))?;
            farthest = farthest.max(far);
        }
        let farthest = (farthest * f64::from(ONE)).ceil() as i32;
        self.tables.push("__FIGURE_REACH", farthest);
        self.moves.push((begins, moves));
        Ok(())
    }

    /// Adds a movement, and says how far any part with these reaches gets in it.
    fn movement(&mut self, figure: &Figure, one: &Move, reaches: &[f64]) -> Result<f64, String> {
        let mut far: f64 = 0.0;
        let mut ends = 0;
        let first = self.tables.len("__POSE_ENDS");
        for pose in &one.poses {
            let posed = figure.posed(pose)?;
            ends += i32::from(pose.ticks);
            self.tables.push("__POSE_ENDS", ends);
            for (stance, reach) in posed.parts.iter().zip(reaches) {
                let away = stance.as_ref().map(|stance| {
                    let square: f64 = stance.at.iter().map(|part| part * part).sum();
                    square.sqrt() + reach
                });
                far = far.max(away.unwrap_or_default());
            }
            let stances = self.stances(&posed);
            self.tables.push("__POSE_STANCES", stances);
        }
        self.tables.push("__MOVE_FIRST", first);
        let last = self.tables.len("__POSE_ENDS") - 1;
        self.tables.push("__MOVE_LAST", last);
        self.tables.push("__MOVE_ONCE", one.once.into());
        Ok(far)
    }

    /// Where the stances of a pose are.
    fn stances(&mut self, posed: &Posed) -> i32 {
        let mut stances = Vec::with_capacity(posed.parts.len());
        for stance in &posed.parts {
            let Some(stance) = stance else {
                stances.push([NONE, 0]);
                continue;
            };
            let turn = stance.rows().into_iter().flatten().map(i32::from).collect();
            let turn = place(&mut self.turns, &turn, self.tables.len("__TURNS") / 9);
            if turn == self.tables.len("__TURNS") / 9 {
                let rows = stance.rows().into_iter().flatten().map(i32::from);
                self.tables.extend("__TURNS", rows);
            }
            // As fine as points, so that parts which hardly move share their place.
            let steps = f64::from(UNIT);
            let at = stance
                .at
                .map(|part| (part * steps).round() as i32 * (ONE / UNIT));
            let known = place(
                &mut self.places,
                &at.to_vec(),
                self.tables.len("__PLACES") / 3,
            );
            if known == self.tables.len("__PLACES") / 3 {
                self.tables.extend("__PLACES", at);
            }
            stances.push([turn, known]);
        }
        let end = self.tables.len("__STANCE_TURN");
        let first = place(&mut self.stances, &stances, end);
        if first == end {
            for [turn, at] in stances {
                self.tables.push("__STANCE_TURN", turn);
                self.tables.push("__STANCE_PLACE", at);
            }
        }
        first
    }

    /// Declares the tables, how many names of movements there are, and whether there is any
    /// figure.
    pub fn finish(mut self, cx: &mut Context<'_>) {
        let names = cx.figures.movements.len() + 1;
        for (begins, moves) in &self.moves {
            // Names are counted from 1. The library has to know which ones a figure lacks.
            let of = |name: usize| moves.get(&name).copied().unwrap_or(NONE);
            let moves = std::iter::once(*begins).chain((1..names).map(of));
            self.tables.extend("__FIGURE_MOVES", moves);
        }
        let once = (0..names).map(|name| self.once.contains(&name).into());
        self.tables.extend("__NAME_ONCE", once);
        let any = Symbol::number(Type::Bool, (!self.moves.is_empty()).into());
        cx.symbols.insert("__HAS_FIGURES", (any, PRELUDE_FILE));
        let names = Symbol::number(Type::U16, names as i32);
        cx.symbols.insert("__MOVEMENTS", (names, PRELUDE_FILE));
        self.tables.declare(cx);
    }
}

/// Where something is, which is `next` if it is new.
fn place<T: Clone + Eq + Hash>(known: &mut Known<T>, what: &T, next: i32) -> i32 {
    *known.entry(what.clone()).or_insert(next)
}

/// The number of a name.
fn name(known: &mut Vec<String>, name: &str) -> Result<usize, String> {
    let place = known.iter().position(|known| known == name);
    let place = place.unwrap_or(known.len());
    if place == MOST_NAMES {
        return Err(format!(
            "the figures of a program have at most {MOST_NAMES} names of movements, and of parts"
        ));
    }
    if place == known.len() {
        known.push(name.to_owned());
    }
    Ok(place + 1)
}
