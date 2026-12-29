//! The layer that letters of at most three colours have for themselves: its rows go up
//! beside the most of everything else, and neither they nor the others wait for ever.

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
use rivet_mir::assets::{LETTER_LAYER_PALETTE, LETTERS, Lettering};
use rivet_mir::{BinOp, Expr, HalOp, LocalId, Program, Stmt, Target, Ty};

const BACK: i32 = 0;
const FRONT: i32 = 1;
/// The tiles for letters, of which a blank takes 96.
const LETTER_TILES: i32 = 200;
/// The cells the list of changes holds beside the letters (`BLANK_BYTES` in
/// `src/canvas.rs`).
const LIST: i32 = 256;

fn hal(op: HalOp, args: Vec<Expr>) -> Stmt {
    Stmt::Hal(None, op, args)
}

/// The cell of a tile of a picture.
fn picture(color: u8) -> i32 {
    Target::Snes.cell(color.into(), LETTER_LAYER_PALETTE).into()
}

/// The cell of a tile for letters, over sprites as the library puts it.
fn letter(tile: i32) -> i32 {
    (1 + tile) | i32::from(Target::Snes.cell_over_sprites())
}

/// Letters 0 to 95 are solid, in the colours 1 to 3 in turn: white, cyan and red.
fn program_of(body: Vec<Stmt>) -> Program {
    let main = func("main", 0, vec![Ty::U16; 4], None, body);
    let mut program = program(vec![], vec![], vec![main]);
    program.assets = assets();
    program.assets.lines = vec![0; 224];
    let solid = |i: usize| tile(|_, _| 1 + (i % 3) as u8)[..16].to_vec();
    program.assets.lettering = Lettering {
        pictures: (0..LETTERS).flat_map(solid).collect(),
        palette: 0,
        first: 1,
        tiles: LETTER_TILES as u16,
        layer: Some([WHITE, CYAN, RED]),
        tightest: None,
    };
    program
}

fn forever(body: Vec<Stmt>) -> Stmt {
    Stmt::Loop {
        cond: None,
        body,
        step: vec![],
    }
}

fn draw(tile: i32, picture: i32) -> Stmt {
    let args = vec![c(tile, Ty::U16), c(picture, Ty::U8), c(0, Ty::I16)];
    hal(HalOp::DrawLetter, args)
}

/// All sprites, all colours, values for all lines and a full blank of letters.
fn everything() -> Vec<Stmt> {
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
    out.extend((0..96).map(|tile| draw(tile, tile)));
    out
}

fn cell(console: &Console, column: i32, row: i32) -> &'static str {
    console.color(column as u32 * 8 + 4, row as u32 * 8 + 4)
}

/// `for (local = 0; local < to; local += 1)`.
fn every(index: u16, to: i32, body: Vec<Stmt>) -> Vec<Stmt> {
    count_up(index, Ty::U16, to, body).to_vec()
}

fn put(layer: i32, value: Expr) -> Stmt {
    hal(
        HalOp::SetCell,
        vec![c(layer, Ty::U8), local(0), local(1), value],
    )
}

/// A full list, the most letters and all rows of their layer change at once, and uploads
/// end at different points of a line. No cell may be lost.
#[test]
fn all_rows_of_letters_arrive_beside_the_most_of_everything_else() {
    for before in (0..6).map(|n| 41 * n) {
        let mut body = vec![end_frame(), end_frame()];
        // Off the screen, in the list.
        body.extend((0..before).map(|i| set_cell(BACK, 32 + i % 32, i / 32, picture(RED))));
        // Every cell of the odd columns.
        let column = bin(BinOp::Or, Ty::U16, local(0), c(1, Ty::U16));
        let args = vec![
            c(FRONT, Ty::U8),
            column,
            local(1),
            bin(BinOp::Add, Ty::U16, local(1), c(letter(0), Ty::U16)),
        ];
        let row = every(0, 32, vec![hal(HalOp::SetCell, args)]);
        body.extend(every(1, 32, row));
        body.extend((0..28).map(|y| set_cell(BACK, 2, y, picture(GREEN))));
        body.extend(everything());
        body.extend([end_frame(), forever(vec![end_frame()])]);
        let mut console = boot(&program_of(body));
        console.run(60);
        console.shot("letter_rows");
        for y in 0..28 {
            let want = ["white", "cyan", "red"][y as usize % 3];
            for x in 0..16 {
                let shown = cell(&console, 2 * x + 1, y);
                assert_eq!(shown, want, "{before} before: {x}, {y}");
            }
            assert_eq!(cell(&console, 2, y), "green", "{before} before: row {y}");
        }
    }
}

/// In every frame the list is full, and so many rows of both kinds change that a blank
/// has time for few of either.
#[test]
fn neither_kind_of_row_holds_up_the_other_for_ever() {
    let toggle = |i, by| {
        let value = bin(BinOp::Xor, Ty::U16, local(i), c(by, Ty::U16));
        Stmt::SetLocal(LocalId(i), value)
    };
    let mut body = vec![end_frame()];
    body.push(Stmt::SetLocal(LocalId(2), c(picture(BLUE), Ty::U16)));
    body.push(Stmt::SetLocal(LocalId(3), c(letter(0), Ty::U16)));
    let mut frame = vec![toggle(2, 1), toggle(3, 1)];
    // More than the list holds, so they go up in rows; and one letter in each row.
    let wide = every(0, LIST / 16, vec![put(BACK, local(2))]);
    let mut rows = wide;
    rows.push(hal(
        HalOp::SetCell,
        vec![c(FRONT, Ty::U8), c(20, Ty::U16), local(1), local(3)],
    ));
    frame.extend(every(1, 28, rows));
    frame.extend((0..28).map(|y| set_cell(BACK, 22, y, picture(GREEN))));
    frame.extend((0..28).map(|y| set_cell(FRONT, 24, y, letter(2))));
    frame.extend(everything());
    frame.push(end_frame());
    body.push(forever(frame));
    let mut console = boot(&program_of(body));
    console.run(200);
    console.shot("rows_of_both_kinds");
    for y in 0..28 {
        assert_eq!(cell(&console, 22, y), "green", "row {y}");
        assert_eq!(cell(&console, 24, y), "red", "row {y} of the letters");
    }
}
