//! Reads what is placed in the maps and levels of a program.

use rivet_assets::{Map, ThingSpec};
use rivet_mir::Target;
use rivet_space::Level as Space;
use rivet_syntax::FileLine;
use rivet_syntax::ast::{Expr, ExprKind, File, Name};

use crate::lines::Lines;
use crate::types::ONE;
use crate::{Files, declared, per_machine};

/// A map or a level of the program that has things.
pub struct Level<'a> {
    /// The name of its declaration.
    pub name: &'a Name,
    /// The path, which problems of the file are reported at.
    pub path: &'a Expr,
    /// How far around the screen things live, in pixels, or around the camera, in 64ths of a
    /// unit.
    pub near: u16,
    pub things: Vec<Placement>,
}

pub struct Placement {
    pub spec: ThingSpec,
    /// Pixels to the right and down and 0, or a `vec`.
    pub place: [i32; 3],
    /// The line of the file it is on.
    pub at: FileLine,
    /// The values, parsed in the order of `spec.values`.
    pub values: Vec<Result<Expr, String>>,
}

/// Reads the things of every map and level. A file with a problem has none here: it is
/// reported when the map or level itself is loaded.
pub fn read<'a>(trees: &'a [File], files: &dyn Files, target: Target) -> Vec<Level<'a>> {
    let items = trees.iter().flat_map(|f| &f.items);
    let level = |asset: declared::Declared<'a>| {
        let read = match asset.constructor.text.as_str() {
            "map" => map,
            "level" => level,
            _ => return None,
        };
        let [path] = asset.args else { return None };
        let path = per_machine::chosen(path, target).ok()?;
        let ExprKind::Str(file) = &path.kind else {
            return None;
        };
        let bytes = files.read(file).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let (near, things) = read(&text, &Lines::new(file, &text))?;
        Some(Level {
            name: &asset.variable.name,
            path,
            near,
            things,
        })
    };
    let levels = items.filter_map(declared::asset).filter_map(level);
    levels.filter(|level| !level.things.is_empty()).collect()
}

fn map(text: &str, lines: &Lines) -> Option<(u16, Vec<Placement>)> {
    let (map, numbers) = Map::parse_with_lines(text).ok()?;
    let things = map.things.into_iter().zip(numbers);
    let place = |(thing, line): (rivet_assets::Thing, usize)| {
        let place = [thing.x.into(), thing.y.into(), 0];
        Placement::new(thing.spec, place, lines.at(line))
    };
    let mut things: Vec<Placement> = things.map(place).collect();
    // The library finds those near the screen from left to right.
    things.sort_by_key(|placed| placed.place[0]);
    Some((map.margin, things))
}

fn level(text: &str, lines: &Lines) -> Option<(u16, Vec<Placement>)> {
    let level = Space::parse(text).ok()?;
    let place = |(spec, line): (&ThingSpec, &rivet_space::level::Line<_>)| {
        let placed: &rivet_space::level::Placed = &line.what;
        let at = lines.at(line.number().unwrap_or_default());
        Placement::new(spec.clone(), placed.at.map(fix), at)
    };
    let near = i64::from(level.near()) * 64 / i64::from(rivet_space::level::PARTS);
    Some((near as u16, level.things().map(place).collect()))
}

/// A length of a level as a `fix`.
pub fn fix(parts: i32) -> i32 {
    let whole = i64::from(rivet_space::level::PARTS);
    let scaled = i64::from(parts) * i64::from(ONE);
    // To the nearest, also below 0.
    (scaled + whole / 2).div_euclid(whole) as i32
}

impl Placement {
    fn new(spec: ThingSpec, place: [i32; 3], at: FileLine) -> Placement {
        let values = spec.values.iter();
        let values = values.map(|(_, value)| rivet_syntax::parse_value(value));
        Placement {
            values: values.collect(),
            spec,
            place,
            at,
        }
    }
}
