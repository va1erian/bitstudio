//! Changed cells in the blank: how many go up at once, beside everything else.
//!
//! The console drops what is written to video memory outside the blank (jgenesis
//! `snes-core/src/ppu.rs`, `write_vram_data_port_low`), so an upload that takes too
//! long is a cell that is missing in the picture.

mod common;

#[path = "common/assets.rs"]
mod assets;

#[path = "common/console.rs"]
mod console;

#[path = "common/program.rs"]
mod program;

use assets::*;
use console::{Console, boot};
use program::*;
use rivet_mir::assets::{Canvas, LETTERS, Lettering};
use rivet_mir::{BinOp, Expr, HalOp, LocalId, Program, Stmt, Ty};

const BACK: i32 = 0;
const FRONT: i32 = 1;
/// The rows of a map.
const ROWS: i32 = 32;
/// The tiles of the hand-made sheet, and where those of letters and the canvas are.
const LETTER_TILES: i32 = 96;
const LETTERS_AT: i32 = 100;
const CANVAS_AT: i32 = 300;

/// What goes up in the blank before the cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Load {
    Nothing,
    /// Sprites, colours, values of lines and the most letters.
    Letters,
    /// The same with the most of the canvas, which never goes with letters.
    Canvas,
}

impl Load {
    /// The cells that the list of changes holds beside it (`BLANK_BYTES` in
    /// `src/canvas.rs`).
    fn list(self) -> i32 {
        match self {
            Load::Nothing => 256,
            Load::Letters => 192,
            Load::Canvas => 64,
        }
    }
}

fn hal(op: HalOp, args: Vec<Expr>) -> Stmt {
    Stmt::Hal(None, op, args)
}

/// The changes that make up a load.
fn changes(load: Load) -> Vec<Stmt> {
    if load == Load::Nothing {
        return vec![];
    }
    // On the last line of the picture, where they cover no centre of a cell.
    let mut out: Vec<Stmt> = (0..128).map(|i| sprite(1, 0, 2 * i, 223, 0)).collect();
    out.push(set_color(20, [0, 0, 0]));
    out.extend((0..3).map(|channel| {
        let words = [0, 224, 0].map(|v| c(v, Ty::U16));
        let mut args = vec![c(channel, Ty::U8)];
        args.extend(words);
        args.push(c(0, Ty::I16));
        hal(HalOp::Lines, args)
    }));
    if load == Load::Letters {
        out.extend((0..LETTER_TILES).map(|tile| {
            let args = vec![c(tile, Ty::U16), c(40, Ty::U8), c(0, Ty::I16)];
            hal(HalOp::DrawLetter, args)
        }));
    } else {
        let args = vec![c(BACK, Ty::U8), c(40, Ty::U16), c(0, Ty::U16)];
        out.push(hal(HalOp::ShowCanvas, args));
    }
    out
}

/// The sheet of the other tests, with solid white letters, and a canvas that goes
/// up in one blank.
fn assets_for(load: Load) -> rivet_mir::assets::Assets {
    let mut assets = assets::assets();
    if load != Load::Nothing {
        assets.lines = vec![0; 224];
        assets.tiles.resize(32 * 600, 0);
    }
    if load == Load::Letters {
        assets.lettering = Lettering {
            pictures: tile(|_, _| WHITE).repeat(LETTERS),
            palette: 0,
            first: LETTERS_AT as u16,
            tiles: LETTER_TILES as u16,
            layer: None,
            tightest: None,
        };
    }
    if load == Load::Canvas {
        assets.canvas = Canvas {
            width: 14,
            height: 8,
            first: CANVAS_AT as u16,
            palette: 0,
        };
    }
    assets
}

/// Runs `work` with `load`, then `EndFrame`, and then `after` for ever.
fn once(load: Load, work: Vec<Stmt>, after: Vec<Stmt>) -> Program {
    let mut body = vec![end_frame(), end_frame()];
    body.extend(work);
    body.extend(changes(load));
    body.push(end_frame());
    body.push(Stmt::Loop {
        cond: None,
        body: after,
        step: vec![],
    });
    let main = func("main", 0, vec![Ty::U16; 3], None, body);
    let mut program = program(vec![], vec![], vec![main]);
    program.assets = assets_for(load);
    program
}

fn cell(console: &Console, column: i32, row: i32) -> &'static str {
    console.color(column as u32 * 8 + 4, row as u32 * 8 + 4)
}

#[test]
fn new_columns_of_both_layers_show_after_one_blank() {
    for load in [Load::Nothing, Load::Letters, Load::Canvas] {
        let columns = [(BACK, 0), (FRONT, 31)];
        let work = columns.iter().flat_map(|&(layer, x)| {
            (0..ROWS).map(move |y| set_cell(layer, x, y, i32::from([RED, GREEN][layer as usize])))
        });
        let mut console = boot(&once(load, work.collect(), vec![]));
        console.run(30);
        console.shot(&format!("columns_{load:?}"));
        for row in 0..28 {
            assert_eq!(cell(&console, 0, row), "red", "{load:?}, row {row}");
            assert_eq!(cell(&console, 31, row), "green", "{load:?}, row {row}");
        }
    }
}

/// The most of everything: the full list goes up last, so its end is what a blank
/// that is too short would lose.
#[test]
fn a_full_list_fits_the_blank_beside_everything_else() {
    let colors = [RED, GREEN, BLUE, YELLOW, CYAN, MAGENTA];
    let names = ["red", "green", "blue", "yellow", "cyan", "magenta"];
    // Scattered over both layers: 5 and 896 have no common factor.
    let spot = |i: i32| ((i * 5 % 896) % 32, (i * 5 % 896) / 32);
    for load in [Load::Nothing, Load::Letters, Load::Canvas] {
        let work = (0..load.list()).map(|i| {
            let (x, y) = spot(i);
            let last = load == Load::Letters && i == load.list() - 1;
            let tile = i32::from(colors[i as usize % 6]);
            let tile = if last {
                LETTERS_AT + LETTER_TILES - 1
            } else {
                tile
            };
            set_cell(i % 2, x, y, tile)
        });
        let mut console = boot(&once(load, work.collect(), vec![]));
        console.run(30);
        console.shot(&format!("full_list_{load:?}"));
        for i in 0..load.list() {
            let (x, y) = spot(i);
            let last = load == Load::Letters && i == load.list() - 1;
            let want = if last { "white" } else { names[i as usize % 6] };
            assert_eq!(cell(&console, x, y), want, "{load:?}, cell {i}");
        }
    }
}

/// `for (local = from; local < to; local += step)`.
fn every(local_index: u16, from: i32, to: i32, step: i32, body: Vec<Stmt>) -> [Stmt; 2] {
    let next = bin(BinOp::Add, Ty::U16, local(local_index), c(step, Ty::U16));
    let mut stmts = count_up(local_index, Ty::U16, to, body);
    stmts[0] = Stmt::SetLocal(LocalId(local_index), c(from, Ty::U16));
    if let Stmt::Loop { step, .. } = &mut stmts[1] {
        *step = vec![Stmt::SetLocal(LocalId(local_index), next)];
    }
    stmts
}

/// Fills both maps: the back with one colour, the even columns of the front with a
/// colour that goes by the row.
fn fill(back: i32, front: Expr) -> Vec<Stmt> {
    let put = |layer, value| {
        hal(
            HalOp::SetCell,
            vec![c(layer, Ty::U8), local(0), local(1), value],
        )
    };
    let back = every(0, 0, 64, 1, vec![put(BACK, c(back, Ty::U16))]);
    let front = every(0, 0, 64, 2, vec![put(FRONT, front)]);
    let row = back.into_iter().chain(front).collect();
    every(1, 0, ROWS, 1, row).to_vec()
}

/// Everything changes twice in one frame, with the most of everything else beside
/// it. It takes several blanks, whose uploads end at different points of a line; no
/// cell may be lost, and none may show the value it had in between.
#[test]
fn more_changes_than_the_list_holds_all_arrive_and_none_shows_an_older_value() {
    let by_row = bin(
        BinOp::Add,
        Ty::U16,
        bin(BinOp::And, Ty::U16, local(1), c(1, Ty::U16)),
        c(i32::from(RED), Ty::U16),
    );
    for (load, before, view) in [Load::Letters, Load::Canvas]
        .into_iter()
        .flat_map(|load| (0..6).map(move |n| (load, 41 * n, n % 2 * 256)))
    {
        // Cells off the screen that take a part of the list.
        let mut work: Vec<Stmt> = (0..before)
            .map(|i| set_cell(BACK, 60, 30, i32::from(WHITE) + i % 2))
            .collect();
        // Magenta must never show.
        work.extend(fill(i32::from(MAGENTA), c(i32::from(MAGENTA), Ty::U16)));
        work.extend(fill(i32::from(WHITE), by_row.clone()));
        work.extend([scroll(BACK, view, 0), scroll(FRONT, view, 0)]);
        // Lines have scrolls of their own, which this must not cover.
        let mut program = once(load, work, vec![end_frame()]);
        if view != 0 {
            let Stmt::Loop { .. } = program.funcs[0].body.last().unwrap() else {
                panic!("it ends with its frames")
            };
            program.funcs[0]
                .body
                .retain(|s| !matches!(s, Stmt::Hal(_, HalOp::Lines, _)));
        }
        let mut console = boot(&program);
        let what = format!("{load:?}, {before} cells before, from x {view}");
        let mut blanks = 0;
        let done = |console: &Console| {
            let all = (0..28).flat_map(|y| (0..32).map(move |x| (x, y)));
            let canvas =
                |x: i32, y: i32| load == Load::Canvas && y < 8 && (8..22).contains(&x) && view != 0;
            all.filter(|&(x, y)| !(canvas(x, y) && x % 2 == 1))
                .all(|(x, y)| {
                    let shown = cell(console, x, y);
                    assert_ne!(shown, "magenta", "{what}: {x},{y}");
                    let want = match (x % 2, y % 2) {
                        (1, _) => "white",
                        (_, 0) => "red",
                        _ => "green",
                    };
                    shown == want
                })
        };
        for _ in 0..60 {
            console.run(1);
            let finished = done(&console);
            blanks += i32::from(!finished && cell(&console, 0, 0) != "black");
            if finished {
                break;
            }
        }
        console.run(10);
        console.shot("changed_twice");
        assert!(done(&console), "{what}: a cell was lost");
        assert!(blanks < 8, "{what}: {blanks} blanks");
    }
}

/// Rows wait for what is left of a blank, and something is left even if every blank
/// has a full list and the most of everything else.
#[test]
fn a_full_list_in_every_frame_does_not_hold_up_rows_for_ever() {
    for load in [Load::Letters, Load::Canvas] {
        // Local 2 changes just as many cells as the list holds, below the screen.
        let toggled = bin(BinOp::Xor, Ty::U16, local(2), c(1, Ty::U16));
        let args = vec![c(BACK, Ty::U8), local(0), local(1), local(2)];
        let cells = every(0, 0, 64, 1, vec![hal(HalOp::SetCell, args)]);
        let mut frame = vec![Stmt::SetLocal(LocalId(2), toggled)];
        frame.extend(every(1, 28, 28 + load.list() / 64, 1, cells.to_vec()));
        // In the first frame these are too many for it.
        frame.extend((0..28).map(|y| set_cell(FRONT, 5, y, i32::from(GREEN))));
        frame.extend(changes(load));
        frame.push(end_frame());
        let mut console = boot(&once(load, vec![], frame));
        console.run(200);
        console.shot(&format!("rows_that_wait_{load:?}"));
        for row in 0..28 {
            assert_eq!(cell(&console, 5, row), "green", "{load:?}, row {row}");
        }
    }
}

/// The rows that show after one `EndFrame` with every other row changed in both
/// layers, `width` cells of each, the palette changed too, and no second one.
fn scattered_rows(width: i32) -> usize {
    let mut setup = vec![];
    for i in 0..8 {
        setup.extend((0..width).map(|x| set_cell(0, 2 * x % 64, 2 * i, i32::from(RED))));
        setup.extend((0..width).map(|x| set_cell(1, 2 * x % 64 + 1, 2 * i + 1, i32::from(GREEN))));
    }
    setup.push(set_color(20, [0, 0, 0]));
    let mut console = boot(&once(Load::Nothing, setup, vec![]));
    console.run(30);
    console.shot(&format!("sixteen_rows_{width}"));
    let whole = |first, row, color| {
        let mut shown = (0..width.min(16)).map(|x| cell(&console, 2 * x + first, row));
        shown.all(|c| c == color)
    };
    let red = (0..8).filter(|i| whole(0, 2 * i, "red")).count();
    red + (0..8).filter(|i| whole(1, 2 * i + 1, "green")).count()
}

#[test]
fn one_blank_takes_at_least_sixteen_scattered_rows() {
    // One cell of each, and all cells of a layer's even or odd columns: more than
    // the list of single cells holds, so that they go up as rows.
    for width in [1, 32] {
        let rows = scattered_rows(width);
        assert_eq!(rows, 16, "{width} cells in each");
    }
}

/// More cells than the list holds, but no more rows than a blank takes: these go up
/// whole, and not a part of them as cells before.
#[test]
fn rows_filled_column_by_column_go_up_in_one_blank() {
    for (rows, colours) in [(20, false), (19, true)] {
        let mut work: Vec<Stmt> = (0..32)
            .flat_map(|x| (0..rows).map(move |y| set_cell(FRONT, x, y, i32::from(GREEN))))
            .collect();
        if colours {
            work.push(set_color(20, [0, 0, 0]));
        }
        let mut console = boot(&once(Load::Nothing, work, vec![]));
        console.run(30);
        for (x, y) in (0..rows).flat_map(|y| (0..32).map(move |x| (x, y))) {
            assert_eq!(cell(&console, x, y), "green", "of {rows} rows: {x},{y}");
        }
    }
}

/// Cells change below a canvas whose tiles are there already, and then it takes its
/// place: in the same frame, or while the changes wait for letters. The rows it
/// covers take more than one blank, in which the changes must not show.
#[test]
fn a_canvas_never_shows_what_was_written_below_it() {
    let below = |color: u8| {
        (0..24).flat_map(move |y| (0..4).map(move |x| set_cell(BACK, x, y, i32::from(color))))
    };
    for with_letters in [false, true] {
        let mut body = vec![end_frame()];
        body.extend(below(RED));
        body.extend((0..6).map(|_| end_frame()));
        let args = vec![c(BACK, Ty::U8), c(0, Ty::U16), c(0, Ty::U16)];
        body.push(hal(HalOp::ShowCanvas, args));
        body.extend(every(0, 0, 12000, 1, vec![])); // the interrupt sends its tiles
        body.extend(below(MAGENTA));
        if with_letters {
            // More than two blanks take, so that the cells wait.
            body.extend((0..195).map(|tile| {
                let args = vec![c(tile, Ty::U16), c(40, Ty::U8), c(0, Ty::I16)];
                hal(HalOp::DrawLetter, args)
            }));
        } else {
            body.push(Stmt::Hal(Some(LocalId(2)), HalOp::CanvasLeft, vec![]));
        }
        body.push(Stmt::Loop {
            cond: None,
            body: vec![end_frame()],
            step: vec![],
        });
        let main = func("main", 0, vec![Ty::U16; 3], None, body);
        let mut program = program(vec![], vec![], vec![main]);
        program.assets = assets_for(Load::Letters);
        program.assets.lettering.tiles = 195;
        program.assets.canvas = Canvas {
            width: 4,
            height: 24,
            first: CANVAS_AT as u16,
            palette: 0,
        };
        let mut console = boot(&program);
        let mut was_red = false;
        for frame in 0..60 {
            console.run(1);
            let shown: Vec<_> = (0..24).map(|y| cell(&console, 1, y)).collect();
            was_red |= shown.iter().all(|&color| color == "red");
            assert!(!shown.contains(&"magenta"), "frame {frame}: {shown:?}");
        }
        assert!(was_red, "the cells before it never showed");
        assert!((0..24).all(|y| cell(&console, 1, y) == "black"), "canvas");
    }
}
