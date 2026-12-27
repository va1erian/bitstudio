//! Puts a program together: declarations, functions and the main loop.

use std::collections::{HashMap, HashSet};

use rivet_assets::Map;
use rivet_mir::assets::{Assets, LETTERS};
use rivet_mir::debug::DebugInfo;
use rivet_mir::score::Score;
use rivet_mir::{CmpOp, Expr, Func, FuncId, Kind, LocalId, Program, Stmt, TableId, Target, Ty};
use rivet_syntax::ast::{File, Item, SoundFile, SoundItem};
use rivet_syntax::{Diagnostic, LineIndex, Span};

use crate::context::{Context, Pools, START, Symbol};
use crate::functions::{Lowered, functions};
use crate::instruments::{self, Instruments};
use crate::limits;
use crate::lower::entity::GROUP;
use crate::maps::BLOCK_CELLS;
use crate::parts::Parts;
use crate::raster::Raster;
use crate::spill::{self, Spill};
use crate::texts::{self, Texts};
use crate::trees::Trees;
use crate::types::Type;
use crate::{
    Files, Options, PRELUDE_FILE, Source, assets, collect, copies, debug, inline, prune, sound,
    space, things,
};

/// ROM tables are at most 32 KiB, so that every machine can index them.
pub const MAX_TABLE_BYTES: usize = 32 * 1024;

/// The most entries of any table: positions are 16-bit numbers.
pub const MAX_ENTRIES: usize = u16::MAX as usize;

/// How many entries of `bytes` a table has room for. The machines of 3D projects have flat
/// memory, and only the numbers that programs count with are a limit.
pub fn table_entries(project: Kind, bytes: u32) -> usize {
    match project {
        Kind::Flat => MAX_TABLE_BYTES / bytes as usize,
        Kind::Space => MAX_ENTRIES,
    }
}

/// Far more than fits a cartridge, and few enough for 16-bit numbers.
const MAX_FUNCS: usize = 8192;

/// Lowers a program; with `table`, one for a debugger, whose table is filled in.
pub fn lower(
    trees: &Trees,
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
    problems: &mut Vec<Diagnostic>,
    table: Option<&mut DebugInfo>,
) -> Program {
    let (trees, sound_trees) = (&trees.code, &trees.sounds);
    let levels = things::read(trees, files);
    let mut cx = context(options, problems);
    collect::types(&mut cx, trees);
    let mut graphics = match options.target.kind() {
        Kind::Flat => assets::load(&mut cx, trees, files, options, counts_letters(sources)),
        Kind::Space => space::load(&mut cx, trees, files, options),
    };
    prelude_constants(&mut cx, options, &graphics, &levels);
    match options.target.kind() {
        Kind::Flat => sounds(&mut cx, sound_trees, files),
        Kind::Space => space::no_sounds(&mut cx, &sound_trees[1..]),
    }
    sampled_constants(&mut cx);
    collect::values(&mut cx, trees);
    things::declare(&mut cx, trees, &levels);
    let lines: Vec<LineIndex> = sources.iter().map(|s| LineIndex::new(&s.text)).collect();
    let lowered = functions(&mut cx, trees, &lines, table.is_some());
    let Lowered {
        mut funcs,
        mut records,
    } = lowered;
    let step = FuncId(funcs.len() as u16);
    funcs.push(frame(&cx, trees));
    funcs.push(things::maker(&cx));
    funcs.push(main_loop(&cx, step));
    records.extend([None, None, None]);
    graphics.assets.instruments = std::mem::take(&mut cx.instruments.carried);
    if options.target.is_console() {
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
            maps: Some(cx.pools.spill.for_hardware()),
            ..graphics.assets
        },
    };
    inline::forwarders(&mut program);
    let numbers = prune::unused(&mut program);
    match table {
        // A debugger wants each variable to keep a place of its own.
        Some(table) => *table = debug::assemble(&cx, trees, records, &numbers),
        None => program.funcs.iter_mut().for_each(copies::merge),
    }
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
fn prelude_constants(
    cx: &mut Context<'_>,
    options: &Options,
    graphics: &assets::Graphics,
    levels: &[things::Level<'_>],
) {
    let most_things = things::most(levels);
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
            Symbol::number(Type::U16, i32::from(options.entities)),
        ),
        ("__GROUP", Symbol::number(Type::U16, i32::from(GROUP))),
        (
            "__FONT",
            Symbol::number(Type::Tile, i32::from(graphics.font)),
        ),
        (
            "__TABLE_ENTRIES",
            Symbol::number(Type::U16, spill::TABLE_ENTRIES as i32),
        ),
        (
            "__FAR_TEXTS",
            Symbol::number(Type::U16, i32::from(texts::FAR)),
        ),
        (
            "__PLAYS_SCORES",
            Symbol::number(Type::Bool, options.target.plays_scores().into()),
        ),
        (
            "__CALLS_AT_BLANKS",
            Symbol::number(Type::Bool, options.target.calls_at_blanks().into()),
        ),
        (
            "__SHOWS_HALF",
            Symbol::number(Type::Bool, (options.blanks() == 2).into()),
        ),
        // At least one, for the array that is as long.
        (
            "__LETTER_TILES",
            Symbol::number(Type::U16, i32::from(cx.letter_tiles.max(1))),
        ),
        (
            "__LETTERS",
            Symbol::number(Type::Tile, i32::from(graphics.letters)),
        ),
        ("__LETTERS_TAKEN", Symbol::table(Type::U16, taken, stages)),
        // A variable cannot begin as an element of a table.
        (
            "__LETTERS_TAKEN_AT_FIRST",
            Symbol::number(Type::U16, at_first),
        ),
        ("__TAILS", Symbol::table(Type::U8, tails, LETTERS as u16)),
        ("__HAS_TAILS", Symbol::number(Type::Bool, has_tails.into())),
        ("__INKS", Symbol::table(Type::U8, inks, ink_count)),
        ("__RECIPROCALS", Symbol::table(Type::I16, reciprocals, 512)),
        (
            "__CANVAS_WIDTH",
            Symbol::number(Type::U16, canvas_width.into()),
        ),
        (
            "__CANVAS_HEIGHT",
            Symbol::number(Type::U16, canvas_height.into()),
        ),
        ("__WIDTHS", Symbol::table(Type::U8, widths, LETTERS as u16)),
        (
            "__THINGS",
            Symbol::number(Type::Bool, (most_things > 0).into()),
        ),
        (
            "__MOST_THINGS",
            Symbol::number(Type::U16, most_things.max(1) as i32),
        ),
        (
            "__LEVEL_COUNT",
            Symbol::number(Type::U16, levels.len() as i32),
        ),
    ];
    let tables = cx.pools.spill.split(cx);
    let tables = tables.map(|(name, n)| (name, Symbol::number(Type::U16, n.into())));
    for (name, symbol) in constants.into_iter().chain(tables) {
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
}

/// Tells the prelude whether effects that are samples have a voice of their own.
fn sampled_constants(cx: &mut Context<'_>) {
    let apart = cx.target == Target::MegaDrive && cx.instruments.has_samples();
    let symbol = Symbol::number(Type::Bool, apart.into());
    let entry = (symbol, crate::PRELUDE_FILE);
    cx.symbols.insert("__SAMPLES_APART", entry);
}

pub fn context<'a>(options: &Options, problems: &'a mut Vec<Diagnostic>) -> Context<'a> {
    let pools = Pools {
        text: TableId(0),
        maps: TableId(1),
        notes: TableId(2),
        cells: TableId(3),
        rasters: TableId(4),
        blocks: TableId(5),
        more_cells: TableId(6),
        far_texts: [TableId(7), TableId(8), TableId(9), TableId(10)],
        spill: Spill::NONE,
        steps: TableId(11),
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
        kinds: Vec::new(),
        switches: Vec::new(),
        lacks_a_level: false,
        images: Vec::new(),
        globals: Vec::new(),
        tables: Vec::new(),
        pools,
        instruments: Instruments::default(),
        score: Score::default(),
        raster: Raster::default(),
        texts: Texts::default(),
        crossed: HashMap::new(),
        problems,
        evaluating: 0,
        literals: HashMap::new(),
    };
    // Position 0 is what variables start as: an empty text, an empty map (it
    // has two sides), silence, which is read like a track, no gradient, and a
    // sheet of one blank tile.
    let empty_block = vec![i32::from(Map::EMPTY); BLOCK_CELLS];
    let pools = [
        ("__TEXT", Ty::U8, Type::U8, vec![0]),
        ("__MAPS", Ty::U16, Type::U16, vec![0; 3]),
        ("__NOTES", Ty::U16, Type::U16, vec![0; sound::TRACK_WORDS]),
        ("__CELLS", Ty::U16, Type::U16, vec![0]),
        ("__RASTERS", Ty::U16, Type::U16, vec![0; 4]),
        ("__BLOCKS", Ty::U16, Type::U16, empty_block),
        ("__MORE_CELLS", Ty::U16, Type::U16, vec![0]),
        ("__FAR_TEXT_0", Ty::U8, Type::U8, vec![0]),
        ("__FAR_TEXT_1", Ty::U8, Type::U8, vec![0]),
        ("__FAR_TEXT_2", Ty::U8, Type::U8, vec![0]),
        ("__FAR_TEXT_3", Ty::U8, Type::U8, vec![0]),
        ("__STEPS", Ty::U8, Type::U8, vec![0]),
    ];
    for (name, ty, language_type, empty) in pools {
        let id = cx.table(name.into(), ty, empty);
        // The length only limits constant indices, which the prelude has none of.
        let symbol = Symbol::table(language_type, id, u16::MAX);
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
    let Pools {
        blocks,
        cells,
        more_cells,
        ..
    } = cx.pools;
    cx.pools.spill = spill::declare(&mut cx, blocks, [cells, more_cells]);
    cx
}

/// Declares the instruments, sounds and songs.
pub fn sounds<'a>(cx: &mut Context<'a>, trees: &'a [SoundFile], files: &dyn Files) {
    instruments::declare(cx, trees, files);
    for item in trees.iter().flat_map(|f| &f.items) {
        match item {
            SoundItem::Sound(group) => sound::sound(cx, group),
            SoundItem::Music(group) => sound::music(cx, group),
            SoundItem::Instrument(_) => {}
        }
    }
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
        Some(Symbol::Global(_, Parts::One(id), None)) => id,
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
        // The library's and the compiler's own functions count too, so the
        // program's may be fewer than the limit.
        let crossed = spans.get(MAX_FUNCS - 1).or(spans.last());
        let _ = cx.error::<()>(crossed.copied().unwrap_or_default(), message);
        return;
    }
    let circle = prune::recursion(funcs).unwrap_or_else(|prune::TooDeep(chain)| {
        let message = "too many functions call each other in a row";
        // The last of them that is the program's own: the library's have no
        // place to be shown, and nor have the compiler's.
        let own = chain.iter().rev().filter_map(|id| spans.get(id.index()));
        let span = own.copied().find(|span| span.file != PRELUDE_FILE);
        let _ = cx.error::<()>(span.unwrap_or_default(), message);
        None
    });
    if let Some(cycle) = circle {
        let (start, message, help) = explain(funcs, &cycle, step);
        let _ = cx.error_help::<()>(spans[start.index()], message, help);
    }
    limits::tables(cx);
}

/// What is wrong with functions that call each other in a circle, which ends
/// with the one it begins with: the function to show it at, a message and help.
fn explain(funcs: &[Func], cycle: &[FuncId], step: FuncId) -> (FuncId, String, &'static str) {
    let ring = &cycle[..cycle.len() - 1];
    let name = |id: &FuncId| funcs[id.index()].name.as_str();
    // Those after the one at `at`, without the library's own. A program may use
    // such names too, and is shown all of them if nothing else is left.
    let after = |at: usize| -> Vec<FuncId> {
        let all = ring.iter().cycle().skip(at + 1).take(ring.len() - 1);
        let all: Vec<FuncId> = all.copied().collect();
        let own = all.iter().filter(|id| !name(id).starts_with("__"));
        let own: Vec<FuncId> = own.copied().collect();
        if own.is_empty() { all } else { own }
    };
    let path = |ids: &[FuncId]| ids.iter().map(name).collect::<Vec<_>>().join(" calls ");
    // A circle through a frame begins at the system that waits.
    if let Some(at) = ring.iter().position(|id| *id == step) {
        let names = after(at);
        let message = format!("a system cannot wait: {}", path(&names));
        let help = "call it from a function and `run` that";
        return (names[0], message, help);
    }
    if let Some(at) = ring.iter().position(|id| name(id) == things::MAKE) {
        let names = after(at);
        let message = format!("a thing cannot open or look at a level: {}", path(&names));
        return (names[0], message, "do it in a system or a script");
    }
    let message = format!("functions may not call themselves: {}", path(cycle));
    (cycle[0], message, "use a loop instead")
}

/// Where a function is declared.
fn span_of(item: &Item) -> Span {
    match item {
        Item::Function(function) => function.name.span,
        Item::System(name, ..) | Item::Handler(name, ..) => name.span,
        _ => Span::default(),
    }
}
