//! The figures of a 3D project, `let HERO = figure("models/hero.figure");`: their parts, and
//! their movements in tables of the library.
//!
//! How every part of a pose is turned is worked out here, so that a game only looks it up.
//! Poses, turns and places that are alike are in the tables once. What the library makes of
//! them is in `prelude/space/figures.rv`.

use std::collections::{HashMap, HashSet};

use rivet_mir::Kind;
use rivet_mir::space::UNIT;
use rivet_space::figure::{Figure, Move, Posed};
use rivet_syntax::{Diagnostic, Span};

use crate::context::{Checked, Context, Symbol};
use crate::declared::Declared;
use crate::growing::Growing;
use crate::meshes::Meshes;
use crate::space::reach;
use crate::types::{ONE, Type};
use crate::{Files, PRELUDE_FILE};

/// The tables of the library.
const TABLES: [(&str, Type); 25] = [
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
    // A turn is one number of each, and a place too. So a table is only full with as many
    // turns as a 16-bit number counts, and a game looks them up without multiplying.
    (TURN[0], Type::I16),
    (TURN[1], Type::I16),
    (TURN[2], Type::I16),
    (TURN[3], Type::I16),
    (TURN[4], Type::I16),
    (TURN[5], Type::I16),
    (TURN[6], Type::I16),
    (TURN[7], Type::I16),
    (TURN[8], Type::I16),
    (PLACE[0], Type::Fix),
    (PLACE[1], Type::Fix),
    (PLACE[2], Type::Fix),
];

/// The tables with the parts of a turn, row by row.
const TURN: [&str; 9] = [
    "__TURN_XX",
    "__TURN_XY",
    "__TURN_XZ",
    "__TURN_YX",
    "__TURN_YY",
    "__TURN_YZ",
    "__TURN_ZX",
    "__TURN_ZY",
    "__TURN_ZZ",
];

/// Those with the parts of a place.
const PLACE: [&str; 3] = ["__PLACE_X", "__PLACE_Y", "__PLACE_Z"];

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
    /// What each figure can do, by its number.
    pub able: Vec<Able>,
    /// Where one is given a movement that it does not have.
    pub unable: Vec<Diagnostic>,
    /// Whether the file of a figure could not be read, so that names may be missing.
    pub lacks_some: bool,
}

/// The movements of a figure.
pub struct Able {
    /// What a program calls it.
    name: String,
    /// The numbers of their names, in the order of its file.
    moves: Vec<usize>,
}

impl Names {
    /// Warns that a figure is given a movement at `at`, both by their numbers, if it does not
    /// have it. The first one is `0`, which all have.
    pub fn check(&mut self, figure: usize, movement: usize, at: Span) {
        let (Some(able), Some(number)) = (self.able.get(figure), movement.checked_sub(1)) else {
            return;
        };
        if able.moves.contains(&movement) {
            return;
        }
        let name = |number: usize| &self.movements[number];
        let (figure, lacks) = (&able.name, name(number));
        let first = able.moves.first().map(|first| name(first - 1));
        let first = first.map_or_else(String::new, |first| format!(", `{first}`"));
        let message =
            format!("`{figure}` has no movement `{lacks}`, so it does its first one{first}");
        let help = format!("write `move {lacks}` and its poses in its file");
        self.unable.push(Diagnostic::new(at, message).help(help));
    }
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
            let named = &mut cx.figures;
            self.add(named, &asset.variable.name.text, &figure, &numbers, meshes)
                .map_err(|message| format!("`{}`, {message}", path.text))?;
            Ok(numbers.into_iter().flatten().collect())
        });
        self.tables.filled(path.span);
        added.or_else(|message| cx.error(path.span, message))
    }

    /// Adds a figure that a program calls `called`, whose parts have the meshes with these
    /// numbers.
    fn add(
        &mut self,
        names: &mut Names,
        called: &str,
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
        let mut able = Vec::new();
        for one in &figure.moves {
            let number = self.tables.len("__MOVE_FIRST");
            let name = name(&mut names.movements, &one.name)?;
            moves.insert(name, number);
            able.push(name);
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
        names.able.push(Able {
            name: called.to_owned(),
            moves: able,
        });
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
            let rows = stance.rows().into_iter().flatten().map(i32::from);
            let turn = place(&mut self.turns, &mut self.tables, &TURN, rows.collect());
            // As fine as points, so that parts which hardly move share their place.
            let steps = f64::from(UNIT);
            let at = stance.at.iter();
            let at = at.map(|part| (part * steps).round() as i32 * (ONE / UNIT));
            let at = place(&mut self.places, &mut self.tables, &PLACE, at.collect());
            stances.push([turn, at]);
        }
        let end = self.tables.len("__STANCE_TURN");
        *self.stances.entry(stances).or_insert_with_key(|stances| {
            for [turn, at] in stances {
                self.tables.push("__STANCE_TURN", *turn);
                self.tables.push("__STANCE_PLACE", *at);
            }
            end
        })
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

/// The number of a turn or a place, whose parts go to the end of `columns` if it is new.
fn place(
    known: &mut Known<Vec<i32>>,
    tables: &mut Growing,
    columns: &[&str],
    parts: Vec<i32>,
) -> i32 {
    let next = tables.len(columns[0]);
    *known.entry(parts).or_insert_with_key(|parts| {
        for (column, part) in columns.iter().zip(parts) {
            tables.push(column, *part);
        }
        next
    })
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
