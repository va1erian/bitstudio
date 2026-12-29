//! Lines of the picture with a colour and a scroll of their own.

mod common;

#[path = "common/assets.rs"]
mod assets;

#[path = "common/console.rs"]
mod console;

#[path = "common/program.rs"]
mod program;

use assets::*;
use console::{Console, boot as power_on};
use program::*;
use rivet_mir::assets::{LETTERS, Lettering};
use rivet_mir::{BinOp, Expr, HalOp, LocalId, Program, Stmt, Ty};

const LINES: usize = 224;
const BACK: i32 = 0;
const FRONT: i32 = 1;
const BACKDROP: i32 = 0;
const BACK_X: i32 = 1;
const FRONT_X: i32 = 2;

/// Where the parts of the pool begin: zeros, a gradient with a band that
/// changes on every line, the same from the last line to the first, and a wave.
const ZEROS: i32 = 0;
const SKY: i32 = 224;
const TURNED: i32 = 448;
const WAVE: i32 = 672;

fn sky(line: usize) -> u16 {
    match line {
        100..132 => [0x001F, 0x03E0, 0x7C00, 0x7FFF][line % 4],
        223 => 0x0155,
        _ => (line as u16 / 7) << 10 | 0x0100,
    }
}

fn wave(line: usize) -> u16 {
    (line as u16 / 4) % 8
}

fn pool() -> Vec<u16> {
    let zeros = std::iter::repeat_n(0, LINES);
    let skies = (0..LINES).chain((0..LINES).rev()).map(sky);
    zeros.chain(skies).chain((0..LINES).map(wave)).collect()
}

fn lines(channel: i32, y: i32, count: i32, from: i32, add: i32) -> Stmt {
    let words = [y, count, from].map(|v| c(v, Ty::U16));
    let mut args = vec![c(channel, Ty::U8)];
    args.extend(words);
    args.push(c(add, Ty::I16));
    Stmt::Hal(None, HalOp::Lines, args)
}

fn full(channel: i32, from: i32, add: i32) -> Stmt {
    lines(channel, 0, 224, from, add)
}

fn with_lines(mut once: Vec<Stmt>, mut every: Vec<Stmt>) -> Program {
    every.push(end_frame());
    once.push(Stmt::Loop {
        cond: None,
        body: every,
        step: vec![],
    });
    let main = func("main", 0, vec![Ty::U16; 3], None, once);
    let mut program = program(vec![], vec![], vec![main]);
    program.assets = assets::assets();
    program.assets.lines = pool();
    program
}

fn boot(once: Vec<Stmt>, every: Vec<Stmt>) -> Console {
    let mut console = power_on(&with_lines(once, every));
    console.run(30);
    console
}

/// The colour `color` as the console shows it.
fn shown(color: u16) -> [u8; 3] {
    [0, 5, 10].map(|shift| {
        let level = u32::from(color >> shift & 31);
        ((level * 255 + 15) / 31) as u8
    })
}

/// Every pixel of the picture.
fn assert_lines(console: &Console, want: impl Fn(usize) -> u16, what: &str) {
    for y in 0..LINES {
        for x in 0..256 {
            let pixel = console.pixel(x, y as u32);
            assert_eq!(pixel, shown(want(y)), "{what}: {x},{y}");
        }
    }
}

/// Marks all rows of both layers changed on every frame.
fn all_rows() -> Vec<Stmt> {
    // Cell 0 of another palette is as blank.
    let toggled = bin(BinOp::And, Ty::U16, local(0), c(1, Ty::U16));
    let value = bin(BinOp::Shl, Ty::U16, toggled, c(10, Ty::U16));
    let cells = [FRONT, BACK].map(|layer| {
        let args = vec![c(layer, Ty::U8), c(63, Ty::U16), local(1), value.clone()];
        Stmt::Hal(None, HalOp::SetCell, args)
    });
    let mut body = count_up(1, Ty::U16, 32, cells.to_vec()).to_vec();
    let next = bin(BinOp::Add, Ty::U16, local(0), c(1, Ty::U16));
    body.push(Stmt::SetLocal(LocalId(0), next));
    body
}

/// Arithmetic for `steps` rounds.
fn busy(steps: i32) -> Vec<Stmt> {
    let add: Expr = bin(BinOp::Add, Ty::U16, local(2), c(77, Ty::U16));
    count_up(1, Ty::U16, steps, vec![Stmt::SetLocal(LocalId(2), add)]).to_vec()
}

#[test]
fn every_line_has_its_colour_from_edge_to_edge() {
    let console = boot(vec![full(BACKDROP, SKY, 0)], vec![]);
    console.shot("lines");
    assert_lines(&console, sky, "still");
}

#[test]
fn colours_stay_right_while_everything_is_uploaded() {
    let mut every = all_rows();
    every.extend([full(BACKDROP, SKY, 0), full(BACK_X, WAVE, 3)]);
    every.extend([full(FRONT_X, WAVE, 0), set_color(5, [255, 0, 0])]);
    every.extend((0..128).map(|i| sprite(1, 0, 400 + i, 0, 0)));
    let mut console = boot(vec![], every);
    for frame in 0..20 {
        console.run(1);
        assert_lines(&console, sky, &format!("frame {frame}"));
    }
}

#[test]
fn a_game_that_misses_frames_keeps_its_colours() {
    let mut every = all_rows();
    every.extend(busy(5000));
    let mut console = boot(vec![full(BACKDROP, SKY, 0)], every);
    for frame in 0..20 {
        console.run(1);
        assert_lines(&console, sky, &format!("frame {frame}"));
    }
}

#[test]
fn a_new_table_is_shown_whole() {
    // One, then the other, each half written after a while.
    let half = |y| lines(BACKDROP, y, 112, TURNED + y, 0);
    let mut every = vec![full(BACKDROP, SKY, 0), end_frame(), half(0)];
    every.extend(busy(6000));
    every.push(half(112));
    let mut console = boot(vec![], every);
    let mut seen = [0; 2];
    for frame in 0..30 {
        console.run(1);
        let turned = console.pixel(0, 0) == shown(sky(223));
        seen[usize::from(turned)] += 1;
        let want = |y| sky(if turned { 223 - y } else { y });
        assert_lines(&console, want, &format!("frame {frame}"));
    }
    assert!(seen[0] > 5 && seen[1] > 5, "{seen:?}");
}

#[test]
fn a_run_starts_where_it_is_asked_to() {
    // Lengths around the four that the copy does at once.
    let mut setup = vec![full(BACKDROP, ZEROS, 0x001F)];
    let runs = [(3, 1), (10, 3), (20, 4), (30, 5), (221, 3)];
    setup.extend(runs.map(|(y, count)| lines(BACKDROP, y, count, ZEROS, 0x7C00)));
    setup.push(lines(BACKDROP, 100, 0, ZEROS, 0x03E0));
    let console = boot(setup, vec![]);
    let inside = |y: usize| {
        let y = y as i32;
        runs.iter()
            .any(|(from, count)| (*from..from + count).contains(&y))
    };
    assert_lines(
        &console,
        |y| if inside(y) { 0x7C00 } else { 0x001F },
        "runs",
    );
}

#[test]
fn colours_go_on_while_letters_go_up() {
    let mut every = vec![];
    every.extend((0..100).map(|tile| {
        let args = [(tile, Ty::U16), (40, Ty::U8), (0, Ty::I16)];
        Stmt::Hal(
            None,
            HalOp::DrawLetter,
            args.map(|(v, ty)| c(v, ty)).to_vec(),
        )
    }));
    every.extend(all_rows());
    let mut program = with_lines(vec![full(BACKDROP, SKY, 0)], every);
    let first = program.assets.tiles.len() / 32;
    program.assets.tiles.resize((first + 100) * 32, 0);
    program.assets.lettering = Lettering {
        pictures: vec![0; 32 * LETTERS],
        palette: 0,
        first: first as u16,
        tiles: 100,
        layer: None,
        tightest: None,
    };
    let mut console = power_on(&program);
    console.run(30);
    for frame in 0..10 {
        console.run(1);
        assert_lines(&console, sky, &format!("frame {frame}"));
    }
}

#[test]
fn runs_of_one_value_have_any_length() {
    let mut setup = vec![full(BACKDROP, SKY, 0)];
    // They begin at lines 0, 1, 3, 6 and so on; the sky stays between them.
    let first = |count: usize| (0..count).sum::<usize>();
    let runs = (1..20).map(|n| lines(BACKDROP, first(n) as i32, n as i32 - 1, ZEROS, 0x03FF));
    setup.extend(runs);
    let console = boot(setup, vec![]);
    let gaps: Vec<usize> = (1..20).map(|n| first(n) + n - 1).collect();
    let want = |y: usize| {
        if y >= 190 || gaps.contains(&y) {
            sky(y)
        } else {
            0x03FF
        }
    };
    assert_lines(&console, want, "runs");
}

#[test]
fn fade_dims_lines_and_leaves_the_table() {
    let console = boot(vec![full(BACKDROP, SKY, 0), fade(5)], vec![]);
    for (y, channel) in [(0, 1), (99, 2), (223, 1)] {
        let bright = shown(sky(y))[channel];
        let dim = console.pixel(3, y as u32)[channel];
        assert!(0 < dim && dim < bright / 2, "line {y}: {dim} of {bright}");
    }
    let setup = vec![full(BACKDROP, SKY, 0), fade(0), end_frame(), fade(15)];
    assert_lines(&boot(setup, vec![]), sky, "bright again");
}

/// Column 10 of a layer filled with a solid tile.
fn column(layer: i32) -> Vec<Stmt> {
    (0..32)
        .map(|y| set_cell(layer, 10, y, i32::from(RED)))
        .collect()
}

/// Where the column starts on each line.
fn assert_column(console: &Console, want: impl Fn(usize) -> i32) {
    for y in 0..LINES {
        let start = (0..256).position(|x| console.color(x, y as u32) == "red");
        assert_eq!(start, Some(want(y) as usize), "line {y}");
    }
}

#[test]
fn every_line_scrolls_on_its_own_and_the_other_layer_does_not() {
    for (layer, channel, other) in [(FRONT, FRONT_X, BACK), (BACK, BACK_X, FRONT)] {
        let mut setup = column(layer);
        setup.push(full(channel, WAVE, 5));
        setup.push(lines(channel, 100, 50, ZEROS, -20));
        let console = boot(setup, vec![]);
        console.shot("line_scroll");
        assert_column(&console, |y| match y {
            100..150 => 80 + 20,
            _ => 80 - 5 - i32::from(wave(y)),
        });
        let mut setup = column(other);
        setup.extend([full(channel, WAVE, 5), scroll(other, -7, 0)]);
        assert_column(&boot(setup, vec![]), |_| 87);
    }
}

#[test]
fn programs_without_lines_have_nothing_of_them() {
    let mut program = with_lines(vec![], vec![full(BACK_X, WAVE, 5)]);
    let with = rivet_w65816::build(&program).expect("it builds");
    assert!(with.listing.contains("rt_lines"));
    assert_eq!(with.ram_used - 0x1_0000, 2688);
    program.assets.lines.clear();
    // The values alone need nothing either: a spotlight has some too.
    for program in [&program, &with_lines(vec![], vec![])] {
        let plain = rivet_w65816::build(program).expect("it builds");
        assert!(!plain.listing.contains("rt_lines"));
        assert!(plain.ram_used < 0x1_0000);
    }
    program.assets.lines = vec![0; 0x4001];
    assert!(rivet_w65816::build(&program).is_err(), "too many");
}
