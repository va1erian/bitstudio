//! Lines of the picture with a colour and a scroll of their own.

mod console;

use console::*;
use rivet_emu::MegaDrive;
use rivet_machine::{Machine, Pad};
use rivet_mir::{BinOp, Expr, HalOp, LocalId, Program, Stmt, Ty};

const LINES: usize = 224;
const BACKDROP: i32 = 0;
const BACK_X: i32 = 1;
const FRONT_X: i32 = 2;

/// Where the parts of the pool begin: zeros, a gradient with a band that
/// changes on every line, the same from the last line to the first, and a wave.
const ZEROS: i32 = 0;
const SKY: i32 = 224;
const TURNED: i32 = 448;
const WAVE: i32 = 672;

/// What the emulator shows for a level of a channel, from black up.
const LEVELS: [u8; 8] = [0, 52, 87, 116, 144, 172, 206, 255];

fn sky(line: usize) -> u16 {
    match line {
        100..132 => [0x00E, 0x0E0, 0xE00, 0xEEE][line % 4],
        // The last line has a colour of its own, for the interrupt there.
        223 => 0x0AA,
        _ => (line as u16 / 28) << 9 | 0x020,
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

fn lines_from(channel: i32, y: i32, count: i32, from: Expr, add: Expr) -> Stmt {
    let args = vec![u8c(channel), u16c(y), u16c(count), from, add];
    hal(HalOp::Lines, args)
}

fn lines(channel: i32, y: i32, count: i32, from: i32, add: i32) -> Stmt {
    lines_from(channel, y, count, u16c(from), i16c(add))
}

fn full(channel: i32, from: i32, add: i32) -> Stmt {
    lines(channel, 0, 224, from, add)
}

fn with_lines(locals: Vec<Ty>, body: Vec<Stmt>) -> Program {
    let mut program = program(locals, Vec::new(), body);
    program.assets.lines = pool();
    program
}

fn boot(once: Vec<Stmt>, mut every: Vec<Stmt>) -> Console {
    let mut body = once;
    every.push(end_frame());
    body.push(forever(every));
    let mut console = Console::boot(&with_lines(vec![Ty::U16; 3], body));
    console.run(BOOT, 0);
    console
}

/// The colour `color` as the console shows it.
fn shown(color: u16) -> [u8; 3] {
    [1, 5, 9].map(|shift| LEVELS[usize::from(color >> shift & 7)])
}

/// Every pixel of the lines that `want` names a colour for.
fn assert_lines(console: &Console, want: impl Fn(usize) -> u16, what: &str) {
    for y in 0..LINES {
        for x in 0..320 {
            assert_eq!(console.pixel(x, y), shown(want(y)), "{what}: {x},{y}");
        }
    }
}

/// Marks all rows of both layers changed on every frame.
fn all_rows() -> Vec<Stmt> {
    let toggled = binary(BinOp::And, Ty::U16, local(0), u16c(1));
    // Colour 0 of any palette is transparent, so nothing shows.
    let value = binary(BinOp::Mul, Ty::U16, toggled, u16c(1 << 13));
    let cells = [FRONT, BACK].map(|layer| {
        let args = vec![u8c(layer), u16c(63), local(1), value.clone()];
        hal(HalOp::SetCell, args)
    });
    let mut body = count(1, 0, 32, cells.to_vec()).to_vec();
    let next = binary(BinOp::Add, Ty::U16, local(0), u16c(1));
    body.push(Stmt::SetLocal(LocalId(0), next));
    body
}

/// `value`, which may use local 1, the number of the round, for `steps` rounds.
fn compute(steps: i32, value: Expr) -> Vec<Stmt> {
    count(1, 0, steps, vec![Stmt::SetLocal(LocalId(2), value)]).to_vec()
}

/// Arithmetic for `steps` rounds.
fn busy(steps: i32) -> Vec<Stmt> {
    compute(steps, binary(BinOp::Add, Ty::U16, local(2), u16c(77)))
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
    every.extend([full(FRONT_X, WAVE, 0), color(5, RED)]);
    every.extend((0..80).map(|i| sprite(2, 0, 400 + i, 0, 0)));
    let mut console = boot(vec![], every);
    for frame in 0..20 {
        console.run(1, 0);
        assert_lines(&console, sky, &format!("frame {frame}"));
    }
}

#[test]
fn a_game_that_misses_frames_keeps_its_colours() {
    let mut every = all_rows();
    every.extend(busy(8000));
    let mut console = boot(vec![full(BACKDROP, SKY, 0)], every);
    for frame in 0..20 {
        console.run(1, 0);
        assert_lines(&console, sky, &format!("frame {frame}"));
    }
}

/// The 68000 cannot be interrupted in a division, so one at the end of a line would
/// send the next colour when the beam is in the picture already.
#[test]
fn divisions_do_not_delay_a_colour() {
    let (word, long) = (Ty::I16, Ty::I32);
    let round = |ty| Expr::Cast(ty, Box::new(local(1)));
    let number = |value| Expr::Const(value, long);
    let divisions = [
        (BinOp::Rem, Ty::U16, local(1), u16c(7)),
        (BinOp::Div, Ty::U16, u16c(60_000), local(1)),
        (BinOp::Rem, word, round(word), i16c(7)),
        (BinOp::Div, word, i16c(-30_000), round(word)),
        (BinOp::Div, long, round(long), number(1009)),
        (BinOp::Rem, long, number(-2_000_000_000), round(long)),
        (BinOp::FixDiv, long, round(long), number(1009)),
    ];
    for (op, ty, a, b) in divisions {
        let what = format!("{a:?} {op:?} {b:?} as {ty:?}");
        let value = Expr::Cast(Ty::U16, Box::new(binary(op, ty, a, b)));
        let every = compute(1500, value);
        let mut console = boot(vec![full(BACKDROP, SKY, 0)], every);
        for frame in 0..60 {
            console.run(1, 0);
            assert_lines(&console, sky, &format!("{what}, frame {frame}"));
        }
    }
}

#[test]
fn a_new_table_is_shown_whole() {
    // One, then the other, each half written after a while.
    let half = |y| lines(BACKDROP, y, 112, TURNED + y, 0);
    let mut every = vec![full(BACKDROP, SKY, 0), end_frame(), half(0)];
    every.extend(busy(9000));
    every.push(half(112));
    let mut console = boot(vec![], every);
    let mut seen = [0; 2];
    for frame in 0..30 {
        console.run(1, 0);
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
    let mut setup = vec![full(BACKDROP, ZEROS, 0x00E)];
    let runs = [(3, 1), (10, 3), (20, 4), (30, 5), (221, 3)];
    setup.extend(runs.map(|(y, count)| lines(BACKDROP, y, count, ZEROS, 0xE00)));
    setup.push(lines(BACKDROP, 100, 0, ZEROS, 0x0E0));
    let console = boot(setup, vec![]);
    let inside = |y: usize| {
        let y = y as i32;
        runs.iter()
            .any(|(from, count)| (*from..from + count).contains(&y))
    };
    assert_lines(&console, |y| if inside(y) { 0xE00 } else { 0x00E }, "runs");
}

#[test]
fn runs_of_one_value_have_any_length() {
    let mut setup = vec![full(BACKDROP, SKY, 0)];
    // They begin at lines 0, 1, 3, 6 and so on; the sky stays between them.
    let first = |count: usize| (0..count).sum::<usize>();
    let runs = (1..20).map(|n| lines(BACKDROP, first(n) as i32, n as i32 - 1, ZEROS, 0x0EE));
    setup.extend(runs);
    let console = boot(setup, vec![]);
    let gaps: Vec<usize> = (1..20).map(|n| first(n) + n - 1).collect();
    let want = |y: usize| {
        if y >= 190 || gaps.contains(&y) {
            sky(y)
        } else {
            0x0EE
        }
    };
    assert_lines(&console, want, "runs");
}

#[test]
fn fade_dims_lines_and_leaves_the_table() {
    let level = |v| hal(HalOp::Fade, vec![u8c(v)]);
    let console = boot(vec![full(BACKDROP, SKY, 0), level(5)], vec![]);
    let dim = |y| {
        let channel = |shift: u16| (u32::from(sky(y) >> shift & 7) * 5 + 7) / 15;
        (channel(1) << 1 | channel(5) << 5 | channel(9) << 9) as u16
    };
    assert_lines(&console, dim, "dim");
    let console = boot(
        vec![full(BACKDROP, SKY, 0), level(5), end_frame(), level(15)],
        vec![],
    );
    assert_lines(&console, sky, "bright again");
}

/// Column 10 of a layer filled with a solid tile.
fn column(layer: i32) -> [Stmt; 2] {
    let args = vec![u8c(layer), u16c(10), local(0), u16c(1)];
    count(0, 0, 32, vec![hal(HalOp::SetCell, args)])
}

/// Where the column starts on each line.
fn assert_column(console: &Console, want: impl Fn(usize) -> i32) {
    for y in 0..LINES {
        let start = (0..320).position(|x| console.hue(x, y) == RED);
        assert_eq!(start, Some(want(y) as usize), "line {y}");
    }
}

#[test]
fn every_line_scrolls_on_its_own() {
    for (layer, channel) in [(FRONT, FRONT_X), (BACK, BACK_X)] {
        let mut setup = column(layer).to_vec();
        setup.push(full(channel, WAVE, 5));
        setup.push(lines(channel, 100, 50, ZEROS, -20));
        let console = boot(setup, vec![]);
        console.shot("line_scroll");
        assert_column(&console, |y| match y {
            100..150 => 80 + 20,
            _ => 80 - 5 - i32::from(wave(y)),
        });
    }
}

#[test]
fn the_other_layer_follows_its_plain_scroll() {
    let scroll = |layer, x| hal(HalOp::Scroll, vec![u8c(layer), x, i16c(0)]);
    let x = Expr::Cast(Ty::I16, Box::new(local(1)));
    for (layer, other) in [(FRONT, BACK_X), (BACK, FRONT_X)] {
        let mut setup = column(layer).to_vec();
        setup.extend([full(other, WAVE, 0), scroll(layer, i16c(-7))]);
        let console = boot(setup.clone(), vec![]);
        assert_column(&console, |_| 87);
        // It may change on every frame, too.
        let next = binary(BinOp::Add, Ty::U16, local(1), u16c(1));
        let next = binary(BinOp::And, Ty::U16, next, u16c(31));
        let every = vec![Stmt::SetLocal(LocalId(1), next), scroll(layer, x.clone())];
        let mut console = boot(setup, every);
        let start = (0..320).position(|x| console.hue(x, 0) == RED);
        console.run(1, 0);
        let moved = (0..320)
            .position(|x| console.hue(x, 0) == RED)
            .expect("seen");
        assert!(moved + 1 == start.expect("seen") || moved == 80, "{moved}");
        assert_column(&console, |_| moved as i32);
    }
}

/// The palette is sent after the rows that wait, when no row is left.
#[test]
fn a_colour_goes_up_in_a_frame_with_lines_and_one_row() {
    let mut setup = column(FRONT).to_vec();
    setup.push(full(BACKDROP, SKY, 0));
    setup.extend(count(1, 0, 20, vec![end_frame()]));
    let cell = vec![u8c(FRONT), u16c(63), u16c(5), u16c(1)];
    setup.extend([hal(HalOp::SetCell, cell), color(1, GREEN)]);
    let console = boot(setup, vec![]);
    assert_eq!(console.hue(84, 20), GREEN);
}

/// The border above belongs to the first line and the one below to the last,
/// and neither has dots of colours on their way to the video chip.
#[test]
fn the_border_goes_on_with_the_first_and_last_colour() {
    let mut every = all_rows();
    every.extend([color(5, RED), full(BACKDROP, SKY, 0), end_frame()]);
    let rom = rivet_m68k::build(&with_lines(vec![Ty::U16; 3], vec![forever(every)]));
    let rom = rom.expect("it builds").bytes;
    let mut machine = MegaDrive::with_border(rom).expect("the ROM loads");
    for frame in 0..BOOT + 20 {
        machine.step([Pad(0); 2]).expect("it runs");
        if frame < BOOT {
            continue;
        }
        let rows: Vec<&[u8]> = machine.picture().chunks(320 * 4).collect();
        let top = rows.len() - 8 - LINES;
        for (index, row) in rows.iter().enumerate() {
            let want = shown(sky(index.saturating_sub(top).min(LINES - 1)));
            let plain = row.as_chunks::<4>().0.iter().all(|p| p[..3] == want);
            assert!(plain, "frame {frame}, line {index} of {}", rows.len());
        }
    }
}

#[test]
fn programs_without_lines_have_nothing_of_them() {
    let mut program = program(Vec::new(), Vec::new(), vec![forever(vec![end_frame()])]);
    let plain = rivet_m68k::build(&program).expect("it builds");
    assert!(!plain.listing.contains("line_ram"));
    program.assets.lines = pool();
    let with = rivet_m68k::build(&program).expect("it builds");
    assert_eq!(with.ram_used - plain.ram_used, 3148);
    program.assets.lines = vec![0; 0x4001];
    assert!(rivet_m68k::build(&program).is_err(), "too many");
    program.assets.lines = vec![1; 224];
    assert!(rivet_m68k::build(&program).is_err(), "no zeros");
}
