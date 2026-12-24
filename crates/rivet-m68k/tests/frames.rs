//! Frame pacing, pads, rows that do not fit in one blank, and crashes.

mod console;

use console::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::assets::Canvas;
use rivet_mir::{BinOp, CmpOp, HalOp, LocalId, Stmt, Target, Ty};

fn pad(player: i32, into: u16) -> Stmt {
    Stmt::Hal(Some(LocalId(into)), HalOp::Pad, vec![u8c(player)])
}

#[test]
fn both_pads_report_every_button() {
    // Draw a cell for every bit held: row 2 for player 1, row 4 for player 2.
    let mut frame = Vec::new();
    for player in 0..2 {
        frame.push(pad(player, 0));
        for bit in 0..8 {
            let held = binary(BinOp::And, Ty::U16, local(0), u16c(1 << bit));
            let row = 2 + 2 * player;
            frame.push(Stmt::If(
                compare(CmpOp::Ne, Ty::U16, held, u16c(0)),
                vec![cell(FRONT, bit, row, 1)],
                vec![cell(FRONT, bit, row, 0)],
            ));
        }
    }
    frame.push(end_frame());
    let program = program(vec![Ty::U16], Vec::new(), vec![forever(frame)]);
    let mut console = Console::boot(&program);
    console.run(BOOT, 0);
    for bit in 0..8 {
        for (first, second) in [(1u16 << bit, 0), (0, 1 << bit)] {
            for _ in 0..4 {
                console
                    .machine
                    .step([Pad(first), Pad(second)])
                    .expect("runs");
            }
            for other in 0..8 {
                let expected = |mask: u16| if mask & 1 << other != 0 { RED } else { BLACK };
                assert_eq!(console.hue(other * 8 + 4, 20), expected(first), "bit {bit}");
                assert_eq!(
                    console.hue(other * 8 + 4, 36),
                    expected(second),
                    "bit {bit}"
                );
            }
        }
    }
}

#[test]
fn rows_beyond_one_blank_follow_in_the_next() {
    let yellow = Target::MegaDrive.cell(1, 1);
    // On A, mark every row of both layers, in columns 0 (front) and 2 (back).
    let fill = count(
        1,
        0,
        32,
        vec![
            hal(HalOp::SetCell, vec![u8c(FRONT), u16c(0), local(1), u16c(1)]),
            hal(
                HalOp::SetCell,
                vec![u8c(BACK), u16c(2), local(1), u16c(i32::from(yellow))],
            ),
        ],
    );
    let body = vec![forever(vec![
        pad(0, 0),
        Stmt::If(
            compare(CmpOp::Eq, Ty::U16, local(0), u16c(16)),
            fill.to_vec(),
            Vec::new(),
        ),
        end_frame(),
    ])];
    let program = program(vec![Ty::U16, Ty::U16], Vec::new(), body);
    let mut console = Console::boot(&program);
    console.run(BOOT, 0);
    let mut seen = Vec::new();
    for _ in 0..8 {
        console.run(1, 16);
        let rows = |x: usize| {
            (0..28)
                .filter(|r| console.hue(x, r * 8 + 4) != BLACK)
                .count()
        };
        seen.push((rows(4), rows(20)));
    }
    console.shot("rows");
    assert_eq!(seen.last(), Some(&(28, 28)), "{seen:?}");
    let partial = seen.iter().find(|&&(front, _)| front > 0).expect("drawn");
    assert!(partial.0 >= 16, "at least 16 rows a blank: {seen:?}");
    assert!(partial.1 < 28, "not everything fits at once: {seen:?}");
    let complete = |s: &(usize, usize)| *s == (28, 28);
    let first = seen.iter().position(|&(f, _)| f > 0).expect("drawn");
    let done = seen.iter().position(complete).expect("finished");
    assert!(done - first <= 3, "{seen:?}");
}

/// Draws the result of `EndFrame` as a column: cell (result, 5), for the
/// frame after a wait that depends on the pad.
#[test]
fn end_frame_counts_the_blanks_that_passed() {
    // With A held, spin for several frames' worth of multiplications.
    let spin = count(
        1,
        0,
        600,
        vec![Stmt::SetLocal(
            LocalId(3),
            binary(
                BinOp::Div,
                Ty::I32,
                rivet_mir::Expr::Const(1_000_000_007, Ty::I32),
                binary(
                    BinOp::Add,
                    Ty::I32,
                    rivet_mir::Expr::Cast(Ty::I32, Box::new(local(1))),
                    rivet_mir::Expr::Const(70_000, Ty::I32),
                ),
            ),
        )],
    );
    let erase = count(
        1,
        0,
        16,
        vec![hal(
            HalOp::SetCell,
            vec![u8c(FRONT), local(1), u16c(5), u16c(0)],
        )],
    );
    let mut frame = vec![
        pad(0, 0),
        Stmt::If(
            compare(CmpOp::Eq, Ty::U16, local(0), u16c(16)),
            spin.to_vec(),
            Vec::new(),
        ),
        Stmt::Hal(Some(LocalId(2)), HalOp::EndFrame, Vec::new()),
    ];
    frame.extend(erase);
    frame.push(hal(
        HalOp::SetCell,
        vec![u8c(FRONT), local(2), u16c(5), u16c(1)],
    ));
    let locals = vec![Ty::U16, Ty::U16, Ty::U16, Ty::I32];
    let program = program(locals, Vec::new(), vec![forever(frame)]);
    let mut console = Console::boot(&program);
    console.run(BOOT, 0);
    let column = |console: &Console| {
        (0..16)
            .filter(|&c| console.hue(c * 8 + 4, 44) == RED)
            .collect::<Vec<_>>()
    };
    assert_eq!(column(&console), [1], "on time");
    let mut slow = Vec::new();
    for _ in 0..60 {
        console.run(1, 16);
        slow.extend(column(&console));
    }
    let worst = slow.iter().max().copied().unwrap_or(0);
    assert!(worst > 1, "{slow:?}");
}

#[test]
fn an_exception_shows_red_and_stops() {
    let body = vec![color(0, BLUE), forever(vec![end_frame()])];
    let program = program(Vec::new(), Vec::new(), body);
    let mut rom = rivet_m68k::build(&program).expect("builds");
    let entry = rom.symbols["game_entry"] as usize;
    // `illegal`
    rom.bytes[entry..entry + 2].copy_from_slice(&[0x4A, 0xFC]);
    let mut machine = rivet_emu::MegaDrive::new(rom.bytes).expect("loads");
    for _ in 0..BOOT {
        machine.step([Pad(0); 2]).expect("runs");
    }
    let pixel = &machine.picture()[4 * (320 * 100 + 160)..][..3];
    assert!(
        pixel[0] > 200 && pixel[1] < 40 && pixel[2] < 40,
        "{pixel:?}"
    );
}

#[test]
fn initial_values_and_large_arrays_are_in_place() {
    use rivet_mir::{Expr, Global, GlobalId};
    let array = |name: &str, ty, len, init| Global {
        name: name.into(),
        ty,
        len,
        init,
    };
    let globals = vec![
        array("big", Ty::U8, Some(30_000), vec![0, 3]),
        array("wide", Ty::I32, Some(2000), vec![0, 0, 2]),
        array("scalar", Ty::U16, None, vec![5]),
    ];
    let elem = |g, i| Expr::Elem(GlobalId(g), Box::new(u16c(i)));
    let as_u16 = |e| Expr::Cast(Ty::U16, Box::new(e));
    let body = vec![
        // Write the far end of both arrays and read it back through a local.
        Stmt::SetLocal(LocalId(0), u16c(29_999)),
        Stmt::SetElem(GlobalId(0), local(0), u8c(4)),
        Stmt::SetElem(GlobalId(1), u16c(1999), Expr::Const(1, Ty::I32)),
        hal(
            HalOp::SetCell,
            vec![u8c(FRONT), u16c(1), u16c(1), as_u16(elem(0, 1))],
        ),
        hal(
            HalOp::SetCell,
            vec![u8c(FRONT), u16c(3), u16c(1), as_u16(elem(1, 2))],
        ),
        hal(
            HalOp::SetCell,
            vec![
                u8c(FRONT),
                u16c(5),
                u16c(1),
                as_u16(Expr::Elem(GlobalId(0), Box::new(local(0)))),
            ],
        ),
        hal(
            HalOp::SetCell,
            vec![u8c(FRONT), u16c(7), u16c(1), as_u16(elem(1, 1999))],
        ),
        hal(
            HalOp::SetCell,
            vec![u8c(FRONT), u16c(9), u16c(1), Expr::Global(GlobalId(2))],
        ),
        forever(vec![end_frame()]),
    ];
    let program = program(vec![Ty::U16], globals, body);
    let mut console = Console::boot(&program);
    console.run(BOOT, 0);
    console.shot("globals");
    let at = |c: usize| console.hue(c * 8 + 2, 10);
    assert_eq!([at(1), at(3), at(5), at(7)], [BLUE, GREEN, WHITE, RED]);
    assert_eq!(at(9), RED, "tile 5 has red in its top left");
}

/// A program that changes a cell in the given rows of both layers every frame.
/// Front cells are in column 0, back cells in column 2. With `colours` the
/// palette is uploaded every frame too.
fn busy_rows(step: i32, colours: bool) -> rivet_mir::Program {
    use rivet_mir::Expr;
    // local 0 counts rows, local 1 alternates between tiles 1 and 2.
    let other = binary(BinOp::Xor, Ty::U16, local(1), u16c(3));
    let mut frame = vec![Stmt::SetLocal(LocalId(1), other)];
    frame.extend(count(
        0,
        0,
        32 / step,
        [(FRONT, 0), (BACK, 2)]
            .map(|(layer, x)| {
                let y: Expr = binary(BinOp::Mul, Ty::U16, local(0), u16c(step));
                hal(HalOp::SetCell, vec![u8c(layer), u16c(x), y, local(1)])
            })
            .to_vec(),
    ));
    frame.extend((0..80).map(|i| sprite(2, 0, 100 + i, 8 + 2 * i, 0)));
    if colours {
        frame.extend([color(0, BLUE), color(1, RED)]);
    }
    frame.push(end_frame());
    let body = vec![Stmt::SetLocal(LocalId(1), u16c(1)), forever(frame)];
    program(vec![Ty::U16, Ty::U16], Vec::new(), body)
}

#[test]
fn rows_changed_every_frame_do_not_starve_the_others() {
    // All 64 rows are twice what one blank can take.
    for colours in [false, true] {
        let mut console = Console::boot(&busy_rows(1, colours));
        console.run(BOOT, 0);
        let mut seen = [false; 2 * 28];
        for _ in 0..12 {
            console.run(1, 0);
            let backdrop = if colours { BLUE } else { BLACK };
            for row in 0..28 {
                seen[row] |= console.hue(4, row * 8 + 4) != backdrop;
                seen[28 + row] |= console.hue(20, row * 8 + 4) != backdrop;
            }
        }
        assert_eq!(seen, [true; 56], "colours: {colours}");
    }
}

/// Makes a program send as much of a canvas as goes into each blank: its picture
/// is asked for again in every frame, so that it is never complete.
fn show_canvas_always(program: &mut rivet_mir::Program) {
    program.assets.canvas = Canvas {
        width: 28,
        height: 16,
        first: 100,
        palette: 0,
    };
    let Some(Stmt::Loop { body, .. }) = program.funcs[0].body.last_mut() else {
        panic!("it ends with its frames")
    };
    body.insert(0, hal(HalOp::ShowCanvas, vec![u8c(BACK), u16c(4), u16c(4)]));
}

/// Returns the address of the first `jsr target` after `from`.
fn call_site(rom: &[u8], from: u32, target: u32) -> usize {
    let [high, low] = (target as u16).to_be_bytes();
    let wanted = [0x4E, 0xB8, high, low];
    let found = rom[from as usize..].windows(4).position(|w| w == wanted);
    from as usize + found.expect("the call is there")
}

/// Scattered rows are the dearest to upload. The backdrop is made blue when
/// the uploads of a blank start and green when they end, so any blue on screen
/// shows lines drawn while video memory was still being written.
#[test]
fn uploads_end_before_the_picture_starts() {
    let every = |colours, canvas| [1, 2, 3, 5].map(|step| (step, colours, canvas));
    let cases = [(false, false), (true, false), (false, true), (true, true)];
    for (step, colours, canvas) in cases.into_iter().flat_map(|(a, b)| every(a, b)) {
        let mut program = busy_rows(step, colours);
        if canvas {
            show_canvas_always(&mut program);
        }
        let mut rom = rivet_m68k::build(&program).expect("builds");
        let mut patch = 0x7000;
        let start = rom.symbols["hal_end_frame"];
        for (routine, color) in [("dma", 0x0E00u16), ("read_pads", 0x00E0)] {
            let target = rom.symbols[routine];
            let site = call_site(&rom.bytes, start, target);
            // move.l #CRAM 0,(VDP_CTRL); move.w #color,(VDP_DATA); jmp target
            let [c0, c1] = color.to_be_bytes();
            let [t0, t1] = (target as u16).to_be_bytes();
            let code = [
                0x23, 0xFC, 0xC0, 0, 0, 0, 0, 0xC0, 0, 4, // control port
                0x33, 0xFC, c0, c1, 0, 0xC0, 0, 0, // data port
                0x4E, 0xF8, t0, t1,
            ];
            assert!(rom.bytes[patch..patch + code.len()].iter().all(|&b| b == 0));
            rom.bytes[patch..patch + code.len()].copy_from_slice(&code);
            // `bsr.w` is the size of the `jsr` it replaces.
            let displacement = (patch - site - 2) as i64;
            assert!(displacement < 0x8000, "patch out of reach");
            rom.bytes[site..site + 2].copy_from_slice(&[0x61, 0x00]);
            rom.bytes[site + 2..site + 4].copy_from_slice(&(displacement as u16).to_be_bytes());
            patch += 0x40;
        }
        let mut machine = rivet_emu::MegaDrive::new(rom.bytes).expect("loads");
        let mut worst = 0;
        for frame in 0..BOOT + 20 {
            machine.step([Pad(0); 2]).expect("runs");
            if frame >= BOOT {
                let blue = |line: usize| {
                    let pixel = &machine.picture()[4 * (320 * line + 300)..][..3];
                    pixel[2] > 128 && pixel[1] < 128
                };
                worst = (0..224)
                    .filter(|&l| blue(l))
                    .max()
                    .map_or(worst, |l| worst.max(l + 1));
            }
        }
        assert_eq!(
            worst, 0,
            "every {step} row(s), colours {colours}, canvas {canvas}: still uploading at line {worst}"
        );
    }
}

/// The promise of docs/architecture.md, in the dearest case: no two rows
/// adjacent and a full sprite list.
#[test]
fn a_blank_takes_the_promised_scattered_rows() {
    for (colours, promised) in [(false, 16), (true, 15)] {
        let rows = scattered_rows_in_one_blank(colours);
        assert!(rows >= promised, "{rows} rows, colours: {colours}");
    }
}

fn scattered_rows_in_one_blank(colours: bool) -> usize {
    let mark = count(
        1,
        0,
        28,
        [(FRONT, 0), (BACK, 2)]
            .map(|(layer, x)| {
                let y = binary(BinOp::And, Ty::U16, local(1), u16c(30));
                hal(HalOp::SetCell, vec![u8c(layer), u16c(x), y, u16c(1)])
            })
            .to_vec(),
    );
    let mut frame = vec![
        pad(0, 0),
        Stmt::If(
            compare(CmpOp::Eq, Ty::U16, local(0), u16c(16)),
            mark.to_vec(),
            Vec::new(),
        ),
    ];
    frame.extend((0..80).map(|i| sprite(2, 0, 100 + i, 8 + 2 * i, 0)));
    if colours {
        frame.push(color(9, WHITE));
    }
    frame.push(end_frame());
    let program = program(vec![Ty::U16, Ty::U16], Vec::new(), vec![forever(frame)]);
    let mut console = Console::boot(&program);
    console.run(BOOT, 0);
    let mut first = 0;
    for _ in 0..8 {
        console.run(1, 16);
        let rows = |x: usize| {
            (0..28)
                .filter(|r| console.hue(x, r * 8 + 4) != BLACK)
                .count()
        };
        // 14 rows of each layer, all on screen.
        first = rows(4) + rows(20);
        if first > 0 {
            break;
        }
    }
    first
}
