//! Puts a program together: declarations, functions and the main loop.

use std::collections::{HashMap, HashSet};

use rivet_assets::Map;
use rivet_mir::assets::Assets;
use rivet_mir::debug::DebugInfo;
use rivet_mir::score::Score;
use rivet_mir::testing::Tests;
use rivet_mir::{Func, FuncId, Kind, Program, TableId, Ty};
use rivet_syntax::ast::{File, Item, SoundFile, SoundItem};
use rivet_syntax::{Diagnostic, LineIndex, Span};

use crate::constants::{prelude_constants, sampled_constants};
use crate::context::{Context, Pools, Symbol};
use crate::functions::{Lowered, functions};
use crate::instruments::{self, Instruments};
use crate::interface::{self, Interfaces};
use crate::letter_use::LetterUse;
use crate::limits;
use crate::maps::BLOCK_CELLS;
use crate::nearest::Guesses;
use crate::raster::Raster;
use crate::spill::{self, Spill};
use crate::texts::Texts;
use crate::trees::Trees;
use crate::types::Type;
use crate::unused::{self, Uses};
use crate::{
    Files, Options, PRELUDE_FILE, Source, Warnings, assets, collect, copies, debug, inline, prune,
    saved, sound, space, testing, things, turns,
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

/// What a compile makes beside the program, where it is wanted.
#[derive(Default)]
pub struct Extras<'t> {
    /// For a debugger.
    pub table: Option<&'t mut DebugInfo>,
    /// For a program with tests.
    pub tests: Option<&'t mut Tests>,
    /// What is no mistake, but hardly meant.
    pub warnings: Option<&'t mut Warnings>,
}

/// Far more than fits a cartridge, and few enough for 16-bit numbers.
const MAX_FUNCS: usize = 8192;

/// Lowers a program; with `extras`, one for a debugger or with tests, and fills those in.
pub fn lower(
    trees: &Trees,
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
    problems: &mut Vec<Diagnostic>,
    extras: Extras<'_>,
) -> Program {
    let (table, tests) = (extras.table, extras.tests);
    let first_test = trees.first_test;
    let (trees, sound_trees) = (&trees.code, &trees.sounds);
    let levels = things::read(trees, files);
    let parsed = problems.is_empty();
    let mut cx = context(options, problems);
    cx.interfaces = Interfaces::read(sources, files);
    cx.testing = tests.is_some().then(|| testing::Testing::new(first_test));
    testing::items(&mut cx, trees);
    collect::types(&mut cx, trees);
    let mut graphics = match options.target.kind() {
        Kind::Flat => assets::load(&mut cx, trees, files, options, LetterUse::of(sources)),
        Kind::Space => space::load(&mut cx, trees, files, options),
    };
    prelude_constants(&mut cx, options, &graphics, &levels);
    let next = collect::functions(&mut cx, trees);
    sounds(&mut cx, sound_trees, files);
    sampled_constants(&mut cx);
    collect::values(&mut cx, trees, next);
    things::declare(&mut cx, trees, &levels);
    let lines: Vec<LineIndex> = sources.iter().map(|s| LineIndex::new(&s.text)).collect();
    let lowered = functions(&mut cx, trees, &lines, table.is_some());
    if let Some(warnings) = extras.warnings {
        warnings.unused = unused::warnings(&cx, &trees[1..], sources);
        warnings.unable = std::mem::take(&mut cx.figures.unable);
    }
    let Lowered {
        mut funcs,
        mut records,
    } = lowered;
    let step = FuncId(funcs.len() as u16);
    funcs.push(turns::frame(&cx, trees));
    funcs.push(things::maker(&cx));
    funcs.push(saved::all(&cx));
    funcs.push(turns::main_loop(&cx, step));
    records.extend([None, None, None, None]);
    graphics.assets.instruments = std::mem::take(&mut cx.instruments.carried);
    if options.target.is_console() {
        graphics.assets.ranges = std::mem::take(&mut cx.instruments.ranges);
    }
    graphics.assets.score = std::mem::take(&mut cx.score);
    let entry = FuncId((funcs.len() - 1) as u16);
    let thread = tests
        .is_some()
        .then(|| testing::Thread::new(&cx, &mut funcs, step));
    check(&mut cx, &funcs, trees, step);
    let interface = interface::problems(&cx, sources);
    // A source that cannot be read to its end lacks something anyway. Otherwise the rest of
    // the program is right only once its sources are, so nothing else is said.
    if parsed && !interface.is_empty() {
        *cx.problems = interface;
    }
    let roots = thread.map_or_else(Vec::new, |thread| {
        thread.add(&mut funcs, trees, 1 + first_test)
    });
    records.resize_with(funcs.len(), || None);
    let at_blank = options.target.calls_at_blanks();
    let at_blank = at_blank.then(|| turns::prelude(&cx, "__sound_until"));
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
    inline::operations(&mut program);
    // A PC has the time for a call, and says which line a mistake is in.
    if table.is_none() && options.target.is_console() {
        inline::values(&mut program);
    }
    let numbers = prune::unused(&mut program, &roots);
    if let Some(tests) = tests {
        *tests = testing::assemble(&cx, trees, sources, &lines, &roots, &numbers);
    }
    match table {
        // A debugger wants each variable to keep a place of its own.
        Some(table) => *table = debug::assemble(&cx, trees, records, &numbers),
        None => program.funcs.iter_mut().for_each(copies::merge),
    }
    program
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
        sounds: HashSet::new(),
        constants: Vec::new(),
        enums: Vec::new(),
        structs: Vec::new(),
        instances: Vec::new(),
        struct_tables: Vec::new(),
        is_full: false,
        components: Vec::new(),
        events: Vec::new(),
        functions: Vec::new(),
        scripts: Vec::new(),
        kinds: Vec::new(),
        switches: Vec::new(),
        figures: Default::default(),
        lacks_a_level: false,
        images: Vec::new(),
        rows: HashMap::new(),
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
        bound: None,
        chosen: Default::default(),
        computed: 0,
        guesses: Guesses::default(),
        uses: Uses::default(),
        saving: saved::Saving::default(),
        literals: HashMap::new(),
        placing: None,
        interfaces: Interfaces::default(),
        testing: None,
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
    cx.sounds = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| match item {
            SoundItem::Sound(group) | SoundItem::Music(group) => Some(group.name.text.as_str()),
            SoundItem::Instrument(_) => None,
        })
        .collect();
    instruments::declare(cx, trees, files);
    for item in trees.iter().flat_map(|f| &f.items) {
        match item {
            SoundItem::Sound(group) => sound::sound(cx, group),
            SoundItem::Music(group) => sound::music(cx, group),
            SoundItem::Instrument(_) => {}
        }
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
pub fn span_of(item: &Item) -> Span {
    match item {
        Item::Function(function) => function.name.span,
        Item::System(name, ..) | Item::Handler(name, ..) | Item::Test(name, _) => name.span,
        _ => Span::default(),
    }
}
