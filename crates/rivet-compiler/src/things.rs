//! What is placed in the levels of a program: reads the things of its maps,
//! and lowers them to tables and to the function that makes one.
//!
//! A function with `@place` is one that a map can name. What happens when is up to
//! `prelude/things.rv`: this file only gives it, for each thing, its place, kind
//! and life, and `__make`, which calls the function of its kind with its values.

use rivet_assets::{Life, Map, Thing};
use rivet_mir::{CmpOp, Expr as Mir, Func, LocalId, Stmt, TableId, Ty};
use rivet_syntax::ast::{Expr, ExprKind, File, Function, Item, Name};
use rivet_syntax::{FileLine, Site};

use crate::context::{Checked, Context, Symbol};
use crate::lower::Lowerer;
use crate::parts::Parts;
use crate::program::MAX_TABLE_BYTES;
use crate::types::Type;
use crate::{Files, PRELUDE_FILE, declared, fold};

/// The function that makes a thing, from its number.
pub const MAKE: &str = "__make";

/// The most kinds: their numbers are bytes.
const MAX_KINDS: usize = 256;

/// What `__make` gives for a thing that is done as soon as it began, as its
/// function gives no entity: neither `none` nor any entity.
const DONE: u16 = 0xFFFE;

/// A map of the program that has things.
pub struct Level<'a> {
    /// The name of its declaration.
    name: &'a Name,
    /// The path, which problems of the file are reported at.
    path: &'a Expr,
    margin: u16,
    things: Vec<Placement>,
}

struct Placement {
    thing: Thing,
    /// The line of the map's file the thing is on.
    at: FileLine,
    /// The values, parsed in the order of `thing.values`.
    values: Vec<Result<Expr, String>>,
}

/// Reads the things of every map. A file with a problem has none here: it is
/// reported when the map itself is loaded.
pub fn read<'a>(trees: &'a [File], files: &dyn Files) -> Vec<Level<'a>> {
    let items = trees.iter().flat_map(|f| &f.items);
    let maps = items
        .filter_map(declared::asset)
        .filter(|asset| asset.constructor.text == "map");
    let level = |asset: declared::Declared<'a>| {
        let [path] = asset.args else { return None };
        let ExprKind::Str(file) = &path.kind else {
            return None;
        };
        let bytes = files.read(file).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let (map, lines) = Map::parse_with_lines(&text).ok()?;
        let lines_of = line_ranges(&text);
        let place = |(thing, line): (Thing, usize)| Placement {
            values: thing
                .values
                .iter()
                .map(|(_, value)| rivet_syntax::parse_value(value))
                .collect(),
            thing,
            at: {
                let (start, end) = lines_of.get(line - 1).copied().unwrap_or_default();
                let path = file.clone();
                FileLine {
                    path,
                    line,
                    start,
                    end,
                }
            },
        };
        let mut things: Vec<_> = map.things.into_iter().zip(lines).map(place).collect();
        // The library finds those near the screen from left to right.
        things.sort_by_key(|placed| placed.thing.x);
        Some(Level {
            name: &asset.variable.name,
            path,
            margin: map.margin,
            things,
        })
    };
    let levels = maps.filter_map(level);
    levels.filter(|level| !level.things.is_empty()).collect()
}

/// The first byte of each line of `text` and the one past its last.
fn line_ranges(text: &str) -> Vec<(u32, u32)> {
    let mut start = 0;
    let range = |line: &str| {
        let from = start;
        start += line.len() as u32;
        (
            from,
            from + line.trim_end_matches(['\r', '\n']).len() as u32,
        )
    };
    text.split_inclusive('\n').map(range).collect()
}

/// How many things the fullest level has.
pub fn most(levels: &[Level<'_>]) -> usize {
    levels.iter().map(|l| l.things.len()).max().unwrap_or(0)
}

/// The functions with `@place`, whose places here are the numbers of the kinds.
fn kinds(trees: &[File]) -> impl Iterator<Item = &Function> {
    trees
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| match item {
            Item::Function(function) if function.placed.is_some() => Some(function),
            _ => None,
        })
}

/// The tables of the prelude, column by column.
#[derive(Default)]
struct Columns {
    x: Vec<i32>,
    y: Vec<i32>,
    kind: Vec<i32>,
    life: Vec<i32>,
    /// Where the values of each begin.
    from: Vec<i32>,
    values: Vec<i32>,
    /// The map, the first thing, the one after the last, and the margin.
    levels: Vec<i32>,
}

impl Columns {
    /// In the order of the tables.
    fn lengths(&self) -> [usize; 7] {
        let Columns {
            x,
            y,
            kind,
            life,
            from,
            values,
            levels,
        } = self;
        [x, y, kind, life, from, values, levels].map(Vec::len)
    }
}

/// Checks all kinds, and declares the tables of the things. Types, functions and
/// constants must be known.
pub fn declare<'a>(cx: &mut Context<'a>, trees: &'a [File], levels: &'a [Level<'a>]) {
    let kinds: Vec<&Function> = kinds(trees).collect();
    cx.kinds = kinds.iter().map(|kind| kind.name.text.as_str()).collect();
    for (number, kind) in kinds.iter().enumerate() {
        let _ = check_kind(cx, kind);
        if number == MAX_KINDS {
            let message = format!("a program has at most {MAX_KINDS} kinds of things");
            let _ = cx.error::<()>(kind.name.span, message);
        }
    }
    let mut columns = Columns::default();
    // How long the columns were after each level, to say which was too much.
    let mut grown = Vec::new();
    for level in levels {
        let Some(Symbol::Value(Type::Map, Parts::One(map))) = cx.symbol(&level.name.text) else {
            continue;
        };
        let first = columns.x.len() as i32;
        for placed in &level.things {
            let known = cx.problems.len();
            let _ = place(cx, &kinds, placed, &mut columns);
            for problem in &mut cx.problems[known..] {
                problem.at = Site::File(placed.at.clone());
            }
        }
        let end = columns.x.len() as i32;
        columns
            .levels
            .extend([map, first, end, i32::from(level.margin)]);
        grown.push((columns.lengths(), level.path.span));
    }
    let tables = [
        ("__THING_X", Type::I16, columns.x),
        ("__THING_Y", Type::I16, columns.y),
        ("__THING_KIND", Type::U8, columns.kind),
        ("__THING_LIFE", Type::U8, columns.life),
        ("__THING_FROM", Type::U16, columns.from),
        ("__THING_VALUES", Type::I32, columns.values),
        ("__LEVELS", Type::U16, columns.levels),
    ];
    for (column, (name, ty, mut data)) in tables.into_iter().enumerate() {
        // No table is empty.
        data.resize(data.len().max(1), 0);
        let len = data.len() as u16;
        let id = cx.table(name.into(), ty.mir(), data);
        let most = MAX_TABLE_BYTES / ty.mir().bytes() as usize;
        if let Some((_, span)) = grown.iter().find(|(lengths, _)| lengths[column] > most) {
            cx.crossed.insert(id.index(), *span);
        }
        cx.symbols
            .insert(name, (Symbol::table(ty, id, len), PRELUDE_FILE));
    }
}

/// Checks what a function needs for its `@place`.
fn check_kind<'a>(cx: &mut Context<'a>, kind: &'a Function) -> Checked<()> {
    let name = &kind.name;
    let Some(Symbol::Function(id)) = cx.symbol(&name.text) else {
        return Ok(());
    };
    let (types, ret) = (cx.functions[id].params.clone(), cx.functions[id].ret);
    let begins = |at: usize, wanted: &str| {
        let param = kind.params.get(at);
        let found = param.is_some_and(|p| p.name.text == wanted && p.value.is_none());
        found && types.get(at) == Some(&Type::I16)
    };
    if !begins(0, "x") || !begins(1, "y") {
        let message = format!(
            "a map can only place `{}` if it begins with its place",
            name.text
        );
        let help = format!("write `fn {}(x: i16, y: i16, ..)`", name.text);
        return cx.error_help(name.span, message, help);
    }
    if !matches!(ret, Type::Unit | Type::Entity | Type::Never) {
        let message = "a function with `@place` gives the `Entity` it made, or nothing";
        return cx.error(name.span, message);
    }
    for (param, ty) in kind.params.iter().zip(&types) {
        if let Some(value) = &param.value
            && *ty != Type::Never
        {
            let _ = cx.eval_parts(value, *ty);
        }
    }
    let look = kind.placed.as_ref().and_then(|placed| placed.look.as_ref());
    let params: Vec<_> = kind.params.iter().map(|p| &p.name).zip(types).collect();
    look.map_or(Ok(()), |look| {
        Lowerer::new(cx, &[], Type::Unit).check_look(&params, look)
    })
}

/// Adds one thing to the tables.
fn place<'a>(
    cx: &mut Context<'a>,
    kinds: &[&'a Function],
    placed: &'a Placement,
    columns: &mut Columns,
) -> Checked<()> {
    let thing = &placed.thing;
    // The place is a line of the map; the caller puts it on the problem.
    let nowhere = rivet_syntax::Span::default();
    let found = kinds.iter().position(|k| k.name.text == thing.kind);
    let Some(number) = found else {
        let message = format!("there is no thing `{}`", thing.kind);
        return cx.error(nowhere, message);
    };
    let kind = kinds[number];
    let Some(Symbol::Function(id)) = cx.symbol(&kind.name.text) else {
        return Ok(());
    };
    let types = cx.functions[id].params.clone();
    let own = kind.params.iter().zip(types).skip(2);
    for (name, _) in &thing.values {
        if !own.clone().any(|(param, _)| param.name.text == *name) {
            let message = format!("`{}` has no value `{name}`", thing.kind);
            return cx.error(nowhere, message);
        }
    }
    let from = columns.values.len();
    for (param, ty) in own {
        let name = &param.name.text;
        let at = thing.values.iter().position(|(given, _)| given == name);
        let value = match (at.map(|at| &placed.values[at]), &param.value) {
            (Some(Ok(value)), _) | (None, Some(value)) => cx.eval(value, ty)?,
            (Some(Err(message)), _) => {
                return cx.error(nowhere, format!("`{name}`: {message}"));
            }
            (None, None) => {
                let message = format!("`{}` needs a value for `{name}`", thing.kind);
                return cx.error(nowhere, message);
            }
        };
        columns.values.push(value);
    }
    let written = kind.placed.as_ref().and_then(|p| p.life.as_ref());
    let usual = written.and_then(|life| Life::from_word(&life.text));
    let life = thing.life.or(usual).unwrap_or(Life::Near);
    columns.x.push(thing.x.into());
    columns.y.push(thing.y.into());
    columns.kind.push(number as i32);
    columns.life.push(match life {
        Life::Near => 0,
        Life::Again => 1,
        Life::Always => 2,
    });
    columns.from.push(from as i32);
    Ok(())
}

/// `__make(thing)`: calls the function of the thing's kind, and gives the
/// entity, `none`, or [`DONE`].
pub fn maker(cx: &Context<'_>) -> Func {
    let table = |name: &str| -> TableId {
        match cx.symbol(name) {
            Some(Symbol::Table(_, Parts::One(id), _)) => id,
            _ => unreachable!("`declare` made {name}"),
        }
    };
    let (thing, from, made) = (LocalId(0), LocalId(1), LocalId(2));
    let of_thing = |name| Mir::Table(table(name), Box::new(Mir::Local(thing)));
    let mut body = vec![Stmt::SetLocal(from, of_thing("__THING_FROM"))];
    let mut used: Vec<i32> = cx.tables[table("__THING_KIND").index()].data.clone();
    used.sort_unstable();
    used.dedup();
    for (number, kind) in cx.kinds.iter().enumerate() {
        let Some(Symbol::Function(id)) = cx.symbol(kind) else {
            continue;
        };
        let info = &cx.functions[id];
        if !used.contains(&(number as i32)) || info.params.len() < 2 {
            continue;
        }
        let mut args = vec![of_thing("__THING_X"), of_thing("__THING_Y")];
        args.extend(info.params[2..].iter().zip(0..).map(|(ty, at)| {
            let index = fold::binary(
                rivet_mir::BinOp::Add,
                Ty::U16,
                Mir::Local(from),
                fold::u16(at),
            );
            let value = Mir::Table(table("__THING_VALUES"), Box::new(index));
            fold::cast(Ty::I32, ty.mir(), value)
        }));
        let gives = info.ret == Type::Entity;
        let result = if gives {
            Mir::Local(made)
        } else {
            fold::u16(DONE)
        };
        let call = vec![
            Stmt::Call(gives.then_some(made), info.id, args),
            Stmt::Return(Some(result)),
        ];
        let number = Mir::Const(number as i32, Ty::U8);
        let this = fold::compare(CmpOp::Eq, Ty::U8, of_thing("__THING_KIND"), number);
        body.push(Stmt::If(this, call, Vec::new()));
    }
    body.push(Stmt::Return(Some(fold::u16(DONE))));
    Func {
        name: MAKE.into(),
        params: 1,
        locals: vec![Ty::U16; 3],
        ret: Some(Ty::U16),
        body,
    }
}
