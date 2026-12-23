//! Frame pacing, pads, rows that do not fit in one blank, and crashes.

mod console;

use console::*;
use rivet_machine::{Machine, Pad};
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
