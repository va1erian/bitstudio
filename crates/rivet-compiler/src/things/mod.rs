//! What is placed in the levels of a program: lowers the things of its maps and
//! levels to tables and to the function that makes one.
//!
//! A function with `@place` is one that a map or a level can name. What happens when is up to
//! `prelude/things.rv`: this file only gives it, for each thing, its place, kind
//! and life, and `__make`, which calls the function of its kind with its values.

mod read;

use rivet_assets::Life;
use rivet_mir::{BinOp, CmpOp, Expr as Mir, Func, Kind, LocalId, Stmt, TableId, Ty};
use rivet_syntax::ast::{Expr, ExprKind, File, Function, Item};

pub use read::{Level, fix, read};

use crate::context::{Checked, Context, KindInfo, Reported, Symbol};
use crate::fold;
use crate::growing::Growing;
use crate::lower::Lowerer;
use crate::parts::Parts;
use crate::types::Type;

use read::Placement;

/// The function that makes a thing, from its number.
pub const MAKE: &str = "__make";

/// The most kinds: their numbers are bytes.
const MAX_KINDS: usize = 256;

/// What `__make` gives for a thing that is done as soon as it began, as its
/// function gives no entity: neither `none` nor any entity.
const DONE: u16 = 0xFFFE;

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

/// How many values a function begins with that are the place of the thing.
fn place_values(kind: Kind) -> usize {
    match kind {
        Kind::Flat => 2,
        Kind::Space => 1,
    }
}

/// The tables of the prelude: one line for each thing, but as many `__THING_VALUES` as they
/// have, from `__THING_FROM` on. Each of the `__LEVELS` is a map or level, its first thing,
/// the one after its last, and how far they live.
fn tables(project: Kind) -> Vec<(&'static str, Type)> {
    let places = place_tables(project).iter();
    let ty = match project {
        Kind::Flat => Type::I16,
        Kind::Space => Type::Fix,
    };
    let mut tables: Vec<_> = places.map(|name| (*name, ty)).collect();
    tables.extend([
        ("__THING_KIND", Type::U8),
        ("__THING_LIFE", Type::U8),
        ("__THING_FROM", Type::U16),
        ("__THING_VALUES", Type::I32),
        ("__LEVELS", Type::U16),
    ]);
    tables
}

/// The tables with the places.
fn place_tables(project: Kind) -> &'static [&'static str] {
    let names = &["__THING_X", "__THING_Y", "__THING_Z"];
    match project {
        Kind::Flat => &names[..2],
        Kind::Space => names,
    }
}

/// Checks all kinds, and declares the tables of the things. Types, functions and
/// constants must be known.
pub fn declare<'a>(cx: &mut Context<'a>, trees: &'a [File], levels: &'a [Level<'a>]) {
    let kinds: Vec<&Function> = kinds(trees).collect();
    cx.kinds = kinds
        .iter()
        .map(|kind| cx.using(&kind.name, |cx| info(cx, kind)))
        .collect();
    for (number, kind) in kinds.iter().enumerate() {
        let _ = cx.using(&kind.name, |cx| check_kind(cx, kind));
        if number == MAX_KINDS {
            let message = format!("a program has at most {MAX_KINDS} kinds of things");
            let _ = cx.error::<()>(kind.name.span, message);
        }
    }
    let mut tables = Growing::new(cx.target.kind(), &tables(cx.target.kind()));
    for level in levels {
        let symbol = cx.using(level.name, |cx| cx.symbol(&level.name.text));
        let Some(Symbol::Value(Type::Map | Type::Level, Parts::One(number))) = symbol else {
            continue;
        };
        let first = tables.len("__THING_KIND");
        for placed in &level.things {
            let known = cx.problems.len();
            cx.placing = Some(placed.at.clone());
            let _ = cx.using(level.name, |cx| place(cx, &kinds, placed, &mut tables));
            cx.placing = None;
            cx.place_problems(known, &placed.at);
        }
        let end = tables.len("__THING_KIND");
        tables.extend("__LEVELS", [number, first, end, level.near.into()]);
        tables.filled(level.path.span);
    }
    tables.declare(cx);
}

/// What `__make` has to know about a kind.
fn info<'a>(cx: &Context<'a>, kind: &'a Function) -> KindInfo<'a> {
    let name = &kind.name.text;
    let yaw = match cx.symbol(name) {
        Some(Symbol::Function(id)) if cx.target.kind() == Kind::Space => {
            let own = kind.params.iter().zip(&cx.functions[id].params);
            let mut own = own.skip(place_values(Kind::Space));
            own.position(|(param, ty)| param.name.text == "yaw" && *ty == Type::U16)
        }
        _ => None,
    };
    KindInfo { name, yaw }
}

/// Checks what a function needs for its `@place`.
fn check_kind<'a>(cx: &mut Context<'a>, kind: &'a Function) -> Checked<()> {
    let name = &kind.name;
    let Some(Symbol::Function(id)) = cx.symbol(&name.text) else {
        return Ok(());
    };
    let (types, ret) = (cx.functions[id].params.clone(), cx.functions[id].ret);
    let begins = |at: usize, wanted: &str, ty: Type| {
        let param = kind.params.get(at);
        let found = param.is_some_and(|p| p.name.text == wanted && p.value.is_none());
        found && types.get(at) == Some(&ty)
    };
    let (is_right, level, first) = match cx.target.kind() {
        Kind::Flat => {
            let is_right = begins(0, "x", Type::I16) && begins(1, "y", Type::I16);
            (is_right, "map", "x: i16, y: i16")
        }
        Kind::Space => (begins(0, "at", Type::Vec), "level", "at: vec"),
    };
    if !is_right {
        let message = format!(
            "a {level} can only place `{}` if it begins with its place",
            name.text
        );
        let help = format!("write `fn {}({first}, ..)`", name.text);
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

/// The value that a map or a level gives. Only there a call can be a `script`, as code has a
/// function for it to name.
fn given<'a>(cx: &mut Context<'a>, value: &'a Expr, ty: Type) -> Checked<Parts<i32>> {
    match (&value.kind, ty) {
        (ExprKind::Call(name, args), Type::Script) => cx.eval_script(value, name, args),
        _ => cx.eval_parts(value, ty),
    }
}

/// Adds one thing to the tables.
fn place<'a>(
    cx: &mut Context<'a>,
    kinds: &[&'a Function],
    placed: &'a Placement,
    tables: &mut Growing,
) -> Checked<()> {
    let spec = &placed.spec;
    // The place is a line of the map; the caller puts it on the problem.
    let nowhere = rivet_syntax::Span::default();
    let found = kinds.iter().position(|k| k.name.text == spec.kind);
    let Some(number) = found else {
        if cx.is_missing(&spec.kind, nowhere) {
            return Err(Reported);
        }
        let message = format!("there is no thing `{}`", spec.kind);
        let help = cx.meant(&spec.kind, kinds.iter().map(|kind| kind.name.text.as_str()));
        return cx.error_maybe_help(nowhere, message, help);
    };
    let kind = kinds[number];
    let Some(Symbol::Function(id)) = cx.symbol(&kind.name.text) else {
        return Ok(());
    };
    let types = cx.functions[id].params.clone();
    let own = kind.params.iter().zip(types);
    let own = own.skip(place_values(cx.target.kind()));
    for (name, _) in &spec.values {
        if !own.clone().any(|(param, _)| param.name.text == *name) {
            let message = format!("`{}` has no value `{name}`", spec.kind);
            let help = cx.meant(name, own.map(|(param, _)| param.name.text.as_str()));
            return cx.error_maybe_help(nowhere, message, help);
        }
    }
    let from = tables.len("__THING_VALUES");
    for (param, ty) in own {
        let name = &param.name.text;
        let at = spec.values.iter().position(|(given, _)| given == name);
        let value = match (at.map(|at| &placed.values[at]), &param.value) {
            (Some(Ok(value)), _) => given(cx, value, ty)?,
            (None, Some(value)) => cx.eval_parts(value, ty)?,
            (Some(Err(message)), _) => {
                return cx.error(nowhere, format!("`{name}`: {message}"));
            }
            (None, None) => {
                let message = format!("`{}` needs a value for `{name}`", spec.kind);
                return cx.error(nowhere, message);
            }
        };
        tables.extend("__THING_VALUES", value);
    }
    let written = kind.placed.as_ref().and_then(|p| p.life.as_ref());
    let usual = written.and_then(|life| Life::from_word(&life.text));
    let life = spec.life.or(usual).unwrap_or(Life::Near);
    for (name, place) in place_tables(cx.target.kind()).iter().zip(placed.place) {
        tables.push(name, place);
    }
    tables.push("__THING_KIND", number as i32);
    let life = match life {
        Life::Near => 0,
        Life::Again => 1,
        Life::Always => 2,
    };
    tables.push("__THING_LIFE", life);
    tables.push("__THING_FROM", from);
    Ok(())
}

/// What the library gives `__make`: the thing, and in a 3D project also where it is in its
/// room, and two numbers for how the room is turned. The first of them is `$FFFF` if a yaw goes
/// the other way in it, or 0, and the second is added to a yaw.
pub fn maker_params(project: Kind) -> Vec<Type> {
    match project {
        Kind::Flat => vec![Type::U16],
        Kind::Space => vec![Type::U16, Type::Vec, Type::U16, Type::U16],
    }
}

/// A yaw of a thing as it is in its room: `(yaw ^ mirror) - mirror + turn`.
fn yaw_in_room(yaw: Mir, mirror: LocalId, turn: LocalId) -> Mir {
    let mirror = || Mir::Local(mirror);
    let turned = fold::binary(BinOp::Xor, Ty::U16, yaw, mirror());
    let turned = fold::binary(BinOp::Sub, Ty::U16, turned, mirror());
    fold::binary(BinOp::Add, Ty::U16, turned, Mir::Local(turn))
}

/// `__make(thing, ..)`: calls the function of the thing's kind, and gives the
/// entity, `none`, or [`DONE`].
pub fn maker(cx: &Context<'_>) -> Func {
    let table = |name: &str| -> TableId {
        match cx.symbol(name) {
            Some(Symbol::Table(_, Parts::One(id), _)) => id,
            _ => unreachable!("`declare` made {name}"),
        }
    };
    let project = cx.target.kind();
    let params = maker_params(project).into_iter();
    let mut locals: Vec<Ty> = params.flat_map(|ty| Parts::of(ty, || ty.mir())).collect();
    let count = locals.len() as u16;
    let (thing, from, made) = (LocalId(0), LocalId(count), LocalId(count + 1));
    locals.extend([Ty::U16; 2]);
    let of_thing = |name| Mir::Table(table(name), Box::new(Mir::Local(thing)));
    let mut body = vec![Stmt::SetLocal(from, of_thing("__THING_FROM"))];
    let mut used: Vec<i32> = cx.tables[table("__THING_KIND").index()].data.clone();
    used.sort_unstable();
    used.dedup();
    for (number, kind) in cx.kinds.iter().enumerate() {
        let Some(Symbol::Function(id)) = cx.symbol(kind.name) else {
            continue;
        };
        let info = &cx.functions[id];
        let Some(own) = info.params.get(place_values(project)..) else {
            continue;
        };
        if !used.contains(&(number as i32)) {
            continue;
        }
        let mut args: Vec<Mir> = match project {
            Kind::Flat => ["__THING_X", "__THING_Y"].map(of_thing).into(),
            Kind::Space => [1, 2, 3].map(|n| Mir::Local(LocalId(n))).into(),
        };
        // Of a `vec` there are three.
        let parts = own.iter().enumerate();
        let parts = parts.flat_map(|(at, ty)| Parts::of(*ty, || (*ty, kind.yaw == Some(at))));
        args.extend(parts.zip(0..).map(|((ty, is_yaw), at)| {
            let index = fold::binary(BinOp::Add, Ty::U16, Mir::Local(from), fold::u16(at));
            let value = Mir::Table(table("__THING_VALUES"), Box::new(index));
            let value = fold::cast(Ty::I32, ty.mir(), value);
            if is_yaw {
                yaw_in_room(value, LocalId(4), LocalId(5))
            } else {
                value
            }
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
        params: count,
        locals,
        ret: Some(Ty::U16),
        body,
    }
}
