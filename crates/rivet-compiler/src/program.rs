//! Puts a program together: declarations, functions and the main loop.

use std::collections::{HashMap, HashSet};

use rivet_mir::assets::{Assets, LETTERS};
use rivet_mir::score::Score;
use rivet_mir::{CmpOp, Expr, Func, FuncId, LocalId, Program, Stmt, TableId, Ty};
use rivet_syntax::ast::{File, Item, Name, SoundFile, SoundItem};
use rivet_syntax::{Diagnostic, LineIndex, Span};

use crate::context::{Context, Pools, START, Symbol};
use crate::instruments::{self, Instruments};
use crate::lower::Lowerer;
use crate::raster::Raster;
use crate::trees::Trees;
use crate::types::Type;
use crate::{Files, Options, Source, assets, collect, copies, inline, prune, sound};

/// ROM tables are at most 32 KiB, so that every machine can index them.
const MAX_TABLE_BYTES: usize = 32 * 1024;

/// Far more than fits a cartridge, and few enough for 16-bit numbers.
const MAX_FUNCS: usize = 8192;

pub fn lower(
    trees: &Trees,
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
    problems: &mut Vec<Diagnostic>,
) -> Program {
    let mut cx = context(options, problems);
    let (trees, sound_trees) = (&trees.code, &trees.sounds);
    collect::types(&mut cx, trees);
    let mut graphics = assets::load(&mut cx, trees, files, options, counts_letters(sources));
    prelude_constants(&mut cx, options, &graphics);
    sounds(&mut cx, sound_trees);
    collect::values(&mut cx, trees);
    let lines: Vec<LineIndex> = sources.iter().map(|s| LineIndex::new(&s.text)).collect();
    let mut funcs = functions(&mut cx, trees, &lines);
    let step = FuncId(funcs.len() as u16);
    funcs.push(frame(&cx, trees));
    funcs.push(main_loop(&cx, step));
    graphics.assets.instruments = std::mem::take(&mut cx.instruments.carried);
    if options.target == rivet_mir::Target::Snes {
        graphics.assets.ranges = std::mem::take(&mut cx.instruments.ranges);
    }
    graphics.assets.score = std::mem::take(&mut cx.score);
    let entry = FuncId((funcs.len() - 1) as u16);
    check(&mut cx, &funcs, trees, step);
    let at_blank = options.target.calls_at_blanks();
    let at_blank = at_blank.then(|| prelude(&cx, "__sound_until"));
    let mut program = Program {
        target: options.target,
        title: options.title.clone(),
        files: sources.iter().map(|s| s.name.clone()).collect(),
        globals: std::mem::take(&mut cx.globals),
        tables: std::mem::take(&mut cx.tables),
        funcs,
        entry,
        at_blank,
        assets: Assets {
            lines: std::mem::take(&mut cx.raster).into_lines(),
            ..graphics.assets
        },
    };
    inline::forwarders(&mut program);
    prune::unused(&mut program);
    program.funcs.iter_mut().for_each(copies::merge);
    program
}

/// Whether a program may put letters of the font in cells: it does so with
/// `front.text`, `front.number` and `letter`. A function or method of its own
/// with such a name only costs it the tiles of the font.
fn counts_letters(sources: &[Source]) -> bool {
    let own = (0..)
        .zip(sources)
        .filter(|(i, _)| *i != crate::PRELUDE_FILE);
    own.into_iter().any(|(i, source)| {
        let (tokens, _) = rivet_syntax::lex(i, &source.text);
        tokens
            .windows(2)
            .any(|pair| matches!(pair[0].text, "text" | "number" | "letter") && pair[1].text == "(")
    })
}

/// Declares the constants the prelude is written with.
fn prelude_constants(cx: &mut Context<'_>, options: &Options, graphics: &assets::Graphics) {
    let widths = graphics.widths.iter().map(|w| i32::from(*w)).collect();
    let widths = cx.table("__WIDTHS".into(), Ty::U8, widths);
    let tails: Vec<i32> = graphics.tails.iter().map(|n| i32::from(*n)).collect();
    let has_tails = tails.iter().any(|&n| n > 0);
    let tails = cx.table("__TAILS".into(), Ty::U8, tails);
    let taken: Vec<i32> = graphics.letters_taken.iter().map(|&n| n.into()).collect();
    let (stages, at_first) = (taken.len() as u16, taken[0]);
    let taken = cx.table("__LETTERS_TAKEN".into(), Ty::U16, taken);
    let mut inks = vec![0];
    inks.extend(graphics.inks.iter().map(|&n| i32::from(n)));
    let ink_count = inks.len() as u16;
    let inks = cx.table("__INKS".into(), Ty::U8, inks);
    // 2^24 / n from 512 on; the first would not fit an `i16`.
    let reciprocals = (512..1024).map(|n| ((1 << 24) / n).min(0x7FFF)).collect();
    let reciprocals = cx.table("__RECIPROCALS".into(), Ty::I16, reciprocals);
    let (canvas_width, canvas_height) = cx.canvas.unwrap_or((0, 0));
    let constants = [
        (
            "__ENTITIES",
            Symbol::Value(Type::U16, i32::from(options.entities)),
        ),
        (
            "__FONT",
            Symbol::Value(Type::Tile, i32::from(graphics.font)),
        ),
        (
            "__PLAYS_SCORES",
            Symbol::Value(Type::Bool, options.target.plays_scores().into()),
        ),
        (
            "__CALLS_AT_BLANKS",
            Symbol::Value(Type::Bool, options.target.calls_at_blanks().into()),
        ),
        // At least one, for the array that is as long.
        (
            "__LETTER_TILES",
            Symbol::Value(Type::U16, i32::from(cx.letter_tiles.max(1))),
        ),
        (
            "__LETTERS",
            Symbol::Value(Type::Tile, i32::from(graphics.letters)),
        ),
        ("__LETTERS_TAKEN", Symbol::Table(Type::U16, taken, stages)),
        // A variable cannot begin as an element of a table.
        (
            "__LETTERS_TAKEN_AT_FIRST",
            Symbol::Value(Type::U16, at_first),
        ),
        ("__TAILS", Symbol::Table(Type::U8, tails, LETTERS as u16)),
        ("__HAS_TAILS", Symbol::Value(Type::Bool, has_tails.into())),
        ("__INKS", Symbol::Table(Type::U8, inks, ink_count)),
        ("__RECIPROCALS", Symbol::Table(Type::I16, reciprocals, 512)),
        (
            "__CANVAS_WIDTH",
            Symbol::Value(Type::U16, canvas_width.into()),
        ),
        (
            "__CANVAS_HEIGHT",
            Symbol::Value(Type::U16, canvas_height.into()),
        ),
        ("__WIDTHS", Symbol::Table(Type::U8, widths, LETTERS as u16)),
    ];
    for (name, symbol) in constants {
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
}

pub fn context<'a>(options: &Options, problems: &'a mut Vec<Diagnostic>) -> Context<'a> {
    let pools = Pools {
        text: TableId(0),
        maps: TableId(1),
        notes: TableId(2),
        cells: TableId(3),
        rasters: TableId(4),
    };
    let mut cx = Context {
        target: options.target,
        entities: options.entities.clamp(1, crate::MAX_ENTITIES),
        letter_tiles: 0,
        canvas: None,
        symbols: HashMap::new(),
        library: HashSet::new(),
        constants: Vec::new(),
        enums: Vec::new(),
        structs: Vec::new(),
        instances: Vec::new(),
        components: Vec::new(),
        events: Vec::new(),
        functions: Vec::new(),
        scripts: Vec::new(),
        images: Vec::new(),
        globals: Vec::new(),
        tables: Vec::new(),
        pools,
        instruments: Instruments::default(),
        score: Score::default(),
        raster: Raster::default(),
        texts: HashMap::new(),
        problems,
        evaluating: 0,
        literals: HashMap::new(),
    };
    // Position 0 is what variables start as: an empty text, an empty map (it
    // has two sides), silence, no gradient, and a sheet of one blank tile.
    let pools = [
        ("__TEXT", Ty::U8, Type::U8, vec![0]),
        ("__MAPS", Ty::U16, Type::U16, vec![0, 0]),
        ("__NOTES", Ty::U16, Type::U16, vec![0]),
        ("__CELLS", Ty::U16, Type::U16, vec![0]),
        ("__RASTERS", Ty::U16, Type::U16, vec![0; 4]),
    ];
    for (name, ty, language_type, empty) in pools {
        let id = cx.table(name.into(), ty, empty);
        // The length only limits constant indices, which the prelude has none of.
        let symbol = Symbol::Table(language_type, id, u16::MAX);
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
    cx
}

/// Declares the instruments, sounds and songs.
pub fn sounds<'a>(cx: &mut Context<'a>, trees: &'a [SoundFile]) {
    instruments::declare(cx, trees);
    for item in trees.iter().flat_map(|f| &f.items) {
        match item {
            SoundItem::Sound(group) => sound::sound(cx, group),
            SoundItem::Music(group) => sound::music(cx, group),
            SoundItem::Instrument(_) => {}
        }
    }
}

fn functions<'a>(cx: &mut Context<'a>, trees: &'a [File], lines: &[LineIndex]) -> Vec<Func> {
    let lower = |cx: &mut Context<'a>, trees: &'a [File]| -> Vec<Func> {
        let items = trees
            .iter()
            .flat_map(|f| &f.items)
            .filter(|item| collect::is_function(item));
        items.map(|item| function(cx, item, lines)).collect()
    };
    // The prelude comes first in the program but is lowered last, when it is
    // known whether lines have values of their own: if none do, it has no code
    // for them.
    let (prelude, own) = trees.split_at(1);
    let own = lower(cx, own);
    for (name, used) in [
        ("__COLORS", cx.raster.colored),
        ("__BANDS", cx.raster.scrolled),
    ] {
        let symbol = Symbol::Value(Type::Bool, i32::from(used));
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
    let mut funcs = lower(cx, prelude);
    funcs.extend(own);
    funcs
}

fn function<'a>(cx: &mut Context<'a>, item: &'a Item, lines: &[LineIndex]) -> Func {
    match item {
        Item::Function(function) => {
            let Some(body) = &function.body else {
                unreachable!("an event is not a function of its own");
            };
            // A name declared twice still gets its own, correct signature.
            let types: Vec<Type> = function
                .params
                .iter()
                .map(|p| scalar_or_never(cx, &p.ty.name))
                .collect();
            let ret = function
                .ret
                .as_ref()
                .map_or(Type::Unit, |ty| scalar_or_never(cx, &ty.name));
            let params: Vec<_> = function.params.iter().map(|p| &p.name).zip(types).collect();
            Lowerer::new(cx, lines, ret).function(&function.name.text, &params, None, body)
        }
        Item::Handler(event, names, body) => {
            let types = match cx.symbol(&event.text) {
                Some(Symbol::Event(id)) => cx.events[id].params.clone(),
                _ => Vec::new(),
            };
            let params: Vec<(&Name, Type)> = names.iter().zip(types).collect();
            let name = format!("on {}", event.text);
            Lowerer::new(cx, lines, Type::Unit).function(&name, &params, None, body)
        }
        Item::System(name, condition, body) => {
            Lowerer::new(cx, lines, Type::Unit).function(&name.text, &[], condition.as_ref(), body)
        }
        _ => unreachable!("not a function"),
    }
}

/// The type a signature names; its problems were reported by `collect`.
fn scalar_or_never(cx: &mut Context<'_>, name: &Name) -> Type {
    let known = cx.problems.len();
    let ty = cx.scalar(name).unwrap_or(Type::Never);
    cx.problems.truncate(known);
    ty
}

/// The numbers of the functions `wanted` chooses, in source order.
fn chosen(trees: &[File], wanted: fn(&Item) -> bool) -> Vec<Stmt> {
    let items = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| collect::is_function(item));
    items
        .enumerate()
        .filter(|(_, item)| wanted(item))
        .map(|(index, _)| Stmt::Call(None, FuncId(index as u16), Vec::new()))
        .collect()
}

/// A new frame, the systems, and the drawing.
fn frame(cx: &Context<'_>, trees: &[File]) -> Func {
    let call = |name| Stmt::Call(None, prelude(cx, name), Vec::new());
    let mut body = vec![call("__frame")];
    body.extend(chosen(trees, |item| matches!(item, Item::System(..))));
    body.push(call("__draw"));
    plain(collect::STEP, Vec::new(), body)
}

/// The bodies of `on start`, then forever: a frame, and the scripts that wait.
fn main_loop(cx: &Context<'_>, step: FuncId) -> Func {
    let mut body = match cx.symbol(START) {
        Some(start @ Symbol::Event(_)) => calls(cx, start),
        _ => unreachable!("the prelude declares {START}"),
    };
    let scripts: Vec<Vec<Stmt>> = cx.scripts.iter().map(|&s| calls(cx, s)).collect();
    let mut frame = vec![Stmt::Call(None, step, Vec::new())];
    let mut locals = Vec::new();
    if !scripts.is_empty() {
        locals.push(Ty::U16);
        frame.extend(run_scripts(cx, scripts, LocalId(0)));
    }
    body.push(Stmt::Loop {
        cond: None,
        body: frame,
        step: Vec::new(),
    });
    plain("main", locals, body)
}

/// Runs the scripts that wait, one after the other.
fn run_scripts(cx: &Context<'_>, scripts: Vec<Vec<Stmt>>, chosen: LocalId) -> [Stmt; 2] {
    let global = |name: &str| match cx.symbol(name) {
        Some(Symbol::Global(_, id, None)) => id,
        _ => unreachable!("the prelude declares {name}"),
    };
    let is = |op, what: Expr, value: usize| {
        let value = Expr::Const(value as i32, Ty::U16);
        Expr::Compare(op, Ty::U16, what.into(), value.into())
    };
    let next = prelude(cx, "__next_script");
    let mut body = vec![Stmt::Call(Some(chosen), next, Vec::new())];
    body.extend(scripts.into_iter().enumerate().map(|(index, call)| {
        let this = is(CmpOp::Eq, Expr::Local(chosen), index + 1);
        Stmt::If(this, call, Vec::new())
    }));
    let all = Stmt::Loop {
        cond: Some(is(CmpOp::Ne, Expr::Global(global("__waiting")), 0)),
        body,
        step: Vec::new(),
    };
    let done = Stmt::SetGlobal(global("__scripted"), Expr::Const(0, Ty::U8));
    [all, done]
}

/// The calls that running a function or an event comes to.
fn calls(cx: &Context<'_>, symbol: Symbol) -> Vec<Stmt> {
    let call = |id: FuncId| Stmt::Call(None, id, Vec::new());
    match symbol {
        Symbol::Function(id) => vec![call(cx.functions[id].id)],
        Symbol::Event(id) => cx.events[id].handlers.iter().copied().map(call).collect(),
        _ => unreachable!("a script is a function or an event"),
    }
}

/// The number of a function of the prelude.
fn prelude(cx: &Context<'_>, name: &str) -> FuncId {
    match cx.symbol(name) {
        Some(Symbol::Function(id)) => cx.functions[id].id,
        _ => unreachable!("the prelude declares {name}"),
    }
}

fn plain(name: &str, locals: Vec<Ty>, body: Vec<Stmt>) -> Func {
    Func {
        name: name.into(),
        params: 0,
        locals,
        ret: None,
        body,
    }
}

/// Checks what only shows in the whole program.
fn check(cx: &mut Context<'_>, funcs: &[Func], trees: &[File], step: FuncId) {
    let items = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| collect::is_function(item));
    let spans: Vec<Span> = items.map(span_of).collect();
    if funcs.len() > MAX_FUNCS {
        let message = format!("a program has at most {MAX_FUNCS} functions");
        let _ = cx.error::<()>(spans[MAX_FUNCS - 1], message);
        return;
    }
    let circle = prune::recursion(funcs).unwrap_or_else(|prune::TooDeep(id)| {
        let message = "too many functions call each other in a row";
        let span = spans.get(id.index()).copied().unwrap_or_default();
        let _ = cx.error::<()>(span, message);
        None
    });
    if let Some(cycle) = circle {
        let name = |id: &FuncId| funcs[id.index()].name.as_str();
        // A circle through a frame begins at the system that waits.
        let waits = cycle.iter().position(|id| *id == step);
        let (start, message, help) = match waits {
            Some(at) => {
                let ring = &cycle[..cycle.len() - 1];
                let names = ring.iter().cycle().skip(at + 1).take(ring.len() - 1);
                let names: Vec<_> = names.collect();
                let path: Vec<&str> = names.iter().map(|id| name(id)).collect();
                let message = format!("a system cannot wait: {}", path.join(" calls "));
                (*names[0], message, "call it from a function and `run` that")
            }
            None => {
                let path: Vec<&str> = cycle.iter().map(name).collect();
                let message = format!(
                    "functions may not call themselves: {}",
                    path.join(" calls ")
                );
                (cycle[0], message, "use a loop instead")
            }
        };
        let _ = cx.error_help::<()>(spans[start.index()], message, help);
    }
    for index in 0..cx.tables.len() {
        let table = &cx.tables[index];
        if table.data.len() * table.ty.bytes() as usize > MAX_TABLE_BYTES {
            let what = match index {
                0 => "the texts",
                1 => "the maps",
                2 => "the sounds",
                3 => "the tiles of several palettes",
                4 => "the gradients and waves",
                _ => &table.name,
            };
            let message = format!("{what} take more than 32 KiB");
            let _ = cx.error::<()>(Span::default(), message);
        }
    }
}

/// Where a function is declared.
fn span_of(item: &Item) -> Span {
    match item {
        Item::Function(function) => function.name.span,
        Item::System(name, ..) | Item::Handler(name, ..) => name.span,
        _ => Span::default(),
    }
}
