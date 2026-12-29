//! Cycle costs of typical game code, printed with `--nocapture`; the limits
//! only catch large regressions.

mod common;

#[path = "common/rivet.rs"]
mod rivet;

#[path = "common/program.rs"]
mod program;

#[path = "common/assets.rs"]
mod assets;

use common::{Bus, init_globals, run_anywhere};

/// Master clock cycles from the entry to the first jump-to-itself.
fn cycles_of(program: &rivet_mir::Program) -> u64 {
    let rom = rivet_w65816::build(program).unwrap_or_else(|e| panic!("{e}"));
    if let Ok(path) = std::env::var("RIVET_LISTING") {
        std::fs::write(path, &rom.listing).unwrap();
    }
    let mut bus = Bus::new(&rom.bytes);
    init_globals(program, &rom, &mut bus);
    run_anywhere(&rom, program, &mut bus).0
}

/// Master cycles one more iteration of `body` costs, with `i` counting.
fn per_iteration(declarations: &str, body: &str) -> u64 {
    let source = |n: u32| {
        format!(
            "{declarations}\non start {{ for i in 0..{n} as u16 {{ {body} }} while true {{}} }}"
        )
    };
    // One of the costs is that of a letter, which needs tiles.
    let font = rivet_compiler::Font {
        file: None,
        letters: Some(100),
    };
    let cycles = |n| {
        let program = rivet::with_font(&source(n), rivet_mir::Target::Snes, font.clone());
        cycles_of(&program)
    };
    (cycles(256) - cycles(128)) / 128
}

#[test]
fn costs_of_common_operations() {
    let arrays = "let mut x: [fix; 128] = [1.5; 128]; let mut vx: [fix; 128] = [0.25; 128];
        let mut w: [u16; 128] = [3; 128]; let mut a: u16 = 40000; let mut b: u16 = 0;
        let mut f: fix = 1.5; let mut g: fix = 0.75; let mut n: i32 = 0;";
    let cases = [
        ("empty loop", ""),
        ("x[i] += vx[i] (fix)", "x[i & 127] += vx[i & 127];"),
        ("x[i] += vx[i], no mask", "x[i] += vx[i];"),
        ("fix add", "f += g;"),
        ("fix compare", "if f < g { b += 1; }"),
        ("fix multiply", "g = f * f;"),
        ("i32 multiply", "n = (a as i32) * (b as i32);"),
        ("i32 shift right 15", "n = n >> 15;"),
        ("u16 multiply", "b = a * i;"),
        ("u16 divide by 10", "b = a / 10;"),
        ("u16 rem by 10", "b = a % 10;"),
        ("array read and write", "w[i & 127] += 1;"),
        ("random(8)", "b = random(8);"),
        (
            "write_letter",
            "front.write_letter((i * 7 & 255) as i16, 5, 97);",
        ),
        ("set_cell", "back.put(i as i16, 3, blank);"),
        (
            "set_cell, changed",
            "back.put((i & 63) as i16, (i >> 6) as i16, blank + 1);",
        ),
        (
            "random tile put",
            "back.put((i & 63) as i16, (i >> 6) as i16, (blank + random(8)));",
        ),
    ];
    for (name, body) in cases {
        let cost = per_iteration(arrays, body);
        println!("{name:28} {cost:6} master cycles");
    }
    // A frame has about 357 000 master cycles.
    let moved = per_iteration(arrays, "x[i] += vx[i];");
    assert!(moved < 1200, "{moved}");
}

/// Cost of `front.part`: what a call takes, and each cell of it.
#[test]
fn costs_of_a_part() {
    let cost = |part: &str| {
        let source = format!(
            "let LAND = tiles(\"gfx/land.png\"); let WORLD = map(\"maps/world.map\");
            let mut x: i16 = 8; let mut n: i16 = 0;
            @place(always) fn car(x: i16, y: i16, number: u16, lane: i16) {{}}
            on start {{ {part} while true {{}} }}"
        );
        let rally = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rally");
        cycles_of(&rivet::with_files(&source, rally))
    };
    let nothing = cost("");
    let costs = |what: &str, part: &str| {
        let cells = |n: u64| cost(&part.replace('#', &n.to_string())) - nothing;
        let each = (cells(28) - cells(4)) / 24;
        let call = cells(4) - 4 * each;
        println!("{what:14} {call:6} master cycles and {each:4} for each cell");
        (call, each)
    };
    let puts = "for i in x..x + # { back.put(i, 8, LAND.at(WORLD.at(i, 8))); }";
    let (_, put) = costs("one by one", puts);
    for (what, part) in [
        ("a row", "back.part(x, 8, #, 1, WORLD, LAND);"),
        ("a column", "back.part(x, 0, 1, #, WORLD, LAND);"),
        (
            "a row of tops",
            "front.part_over(x, 8, #, 1, WORLD, LAND.from(896));",
        ),
    ] {
        let (call, each) = costs(what, part);
        assert!(each * 3 < put && call < 8000, "{what}");
    }
}

/// Cost of one `Sprite` call with its loop, by the pieces of the image.
#[test]
fn costs_of_a_sprite() {
    use rivet_mir::Ty;
    for (image, what) in [(1, "1 piece"), (2, "3 pieces")] {
        let cost = |n: i32| {
            let body = program::count_up(0, Ty::U16, n, vec![assets::sprite(image, 0, 40, 40, 0)]);
            let main = program::entry(vec![Ty::U16], body.into());
            let mut built = program::program(vec![], vec![], vec![main]);
            built.assets = assets::assets();
            cycles_of(&built)
        };
        println!(
            "sprite, {what:18} {:6} master cycles",
            (cost(32) - cost(16)) / 16
        );
    }
}

/// Cost of one `Lines` call for the whole height, with its loop.
#[test]
fn costs_of_lines() {
    use rivet_mir::{Expr, HalOp, Stmt, Ty};
    for (from, add, what) in [
        (0, 5, "one value"),
        (224, 0, "a gradient"),
        (224, 5, "a wave"),
    ] {
        let cost = |n: i32| {
            let args = [
                (1, Ty::U8),
                (0, Ty::U16),
                (224, Ty::U16),
                (from, Ty::U16),
                (add, Ty::I16),
            ];
            let args = args.map(|(value, ty)| Expr::Const(value, ty)).to_vec();
            let body = program::count_up(0, Ty::U16, n, vec![Stmt::Hal(None, HalOp::Lines, args)]);
            let main = program::entry(vec![Ty::U16], body.into());
            let mut built = program::program(vec![], vec![], vec![main]);
            built.assets.lines = vec![0; 448];
            cycles_of(&built)
        };
        let each = (cost(32) - cost(16)) / 16;
        println!("224 lines of {what:15} {each:6} master cycles");
        assert!(each < 40_000, "{each}");
    }
}

/// Cost of one `Spans` call for so many lines, with its loop.
#[test]
fn costs_of_spans() {
    use rivet_mir::{Expr, HalOp, Stmt, Ty};
    for (from, lines, x, to, what) in [
        (0, 224, 0, 256, "alike"),
        (224, 144, 100, 256, "of a circle"),
        (224, 144, 20, 256, "of one at an edge"),
        (224, 144, 100, 120, "of one beside a window"),
        (224, 144, 300, 256, "of one beside the picture"),
    ] {
        let cost = |n: i32| {
            let args = [1, 0, lines, from, x, 0, to];
            let args = args.into_iter().zip(HalOp::Spans.params());
            let args = args.map(|(value, &ty)| Expr::Const(value, ty)).collect();
            let on = Stmt::Hal(None, HalOp::Spotlight, vec![Expr::Const(1, Ty::U8)]);
            let spans = Stmt::Hal(None, HalOp::Spans, args);
            let body = program::count_up(0, Ty::U16, n, vec![spans]);
            let main = program::entry(vec![Ty::U16], [vec![on], body.into()].concat());
            let mut built = program::program(vec![], vec![], vec![main]);
            built.assets.lines = [[0; 224], [72; 224]].concat();
            cycles_of(&built)
        };
        let each = (cost(32) - cost(16)) / 16;
        println!("{lines} lines {what:26} {each:6} master cycles");
        assert!(each < 100_000, "{each}");
    }
}

/// One query over 64 entities, by what it wants of them.
#[test]
fn costs_of_a_query() {
    let cost = |spawned: &str, query: &str| {
        let source = |n: u32| {
            format!(
                "struct Vel {{ x: fix = 0.5 }} struct Idle; struct Rare;
                on start {{ for i in 0..64 {{ {spawned} }}
                    for i in 0..{n} as u16 {{ {query} }} while true {{}} }}"
            )
        };
        let cycles = |n| cycles_of(&rivet::program(&source(n)));
        (cycles(24) - cycles(8)) / 16
    };
    let moving = "for (p: mut Pos, v: Vel) { p.x += v.x; }";
    let all = cost("spawn(Pos, Vel);", moving);
    let none = cost("spawn(Idle);", moving);
    let some = "if i & 7 == 0 { spawn(Pos, Vel); } else { spawn(Idle); }";
    let scattered = cost(some, moving);
    println!("query of 64 entities: all match {all}, none {none}, every eighth {scattered}");
    // A frame has about 357 000 master cycles.
    assert!(none < 5_000, "{none}");
}
