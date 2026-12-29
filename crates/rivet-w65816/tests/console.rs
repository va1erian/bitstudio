//! The hardware layer as seen on the emulated console's screen.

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
use rivet_machine::{Button, Pad};
use rivet_mir::{BinOp, CmpOp, HalOp, LocalId, Program, Stmt, Ty};

/// Runs `setup` once, then `each` and `EndFrame` for ever.
fn scene(locals: Vec<Ty>, mut setup: Vec<Stmt>, mut each: Vec<Stmt>) -> Program {
    each.push(end_frame());
    setup.push(Stmt::Loop {
        cond: None,
        body: each,
        step: vec![],
    });
    let mut program = program(vec![], vec![], vec![func("main", 0, locals, None, setup)]);
    program.assets = assets::assets();
    program
}

fn start(setup: Vec<Stmt>, each: Vec<Stmt>) -> Console {
    let mut console = boot(&scene(vec![], setup, each));
    console.run(10);
    console
}

/// The centre of the picture of cell (`column`, `row`).
fn cell(console: &Console, column: u32, row: u32) -> &'static str {
    console.color(column * 8 + 4, row * 8 + 4)
}

#[test]
fn the_backdrop_takes_the_first_colour() {
    let console = start(vec![set_color(0, [0, 0, 255])], vec![]);
    console.shot("backdrop");
    for (x, y) in [(0, 0), (255, 0), (0, 223), (255, 223), (128, 100)] {
        assert_eq!(console.color(x, y), "blue", "at {x},{y}");
    }
}

#[test]
fn cells_show_on_both_layers_and_both_map_halves() {
    let setup = vec![
        set_cell(0, 1, 1, i32::from(RED)),
        set_cell(1, 2, 1, i32::from(GREEN)),
        set_cell(0, 3, 1, i32::from(RED)),
        set_cell(1, 3, 1, i32::from(BLUE)),
        set_cell(1, 0, 0, i32::from(WHITE)),
        set_cell(1, 31, 27, i32::from(WHITE)),
        set_cell(1, 40, 2, i32::from(CYAN)),
        set_cell(0, 63, 3, i32::from(YELLOW)),
        set_cell(1, 5, 5, 8),
        set_cell(1, 6, 5, 8 | 1 << 14),
    ];
    let console = start(setup.clone(), vec![]);
    console.shot("cells");
    assert_eq!(cell(&console, 1, 1), "red");
    assert_eq!(cell(&console, 2, 1), "green");
    assert_eq!(cell(&console, 3, 1), "blue", "front covers back");
    assert_eq!(console.color(0, 0), "white", "the first line shows row 0");
    assert_eq!(console.color(255, 223), "white");
    assert_eq!(console.color(8, 8), "red");
    assert_eq!(console.color(8, 7), "black");
    assert_eq!(console.color(40, 40), "red");
    assert_eq!(console.color(47, 40), "green");
    assert_eq!(console.color(48, 40), "green", "flipped");
    assert_eq!(console.color(55, 40), "red");

    // Scrolled by 256 and more, the second screen of the map comes into view.
    let mut scrolled = setup;
    scrolled.extend([scroll(1, 256, 0), scroll(0, 256, 0)]);
    let console = start(scrolled, vec![]);
    console.shot("second_screen");
    assert_eq!(cell(&console, 8, 2), "cyan");
    assert_eq!(cell(&console, 31, 3), "yellow");
    assert_eq!(cell(&console, 1, 1), "black");
}

#[test]
fn a_larger_scroll_moves_the_picture_left_and_up_and_wraps() {
    let setup = vec![
        set_cell(1, 10, 10, i32::from(RED)),
        set_cell(0, 0, 0, i32::from(GREEN)),
        scroll(1, 3, 5),
        scroll(0, -16, -8),
    ];
    let console = start(setup, vec![]);
    console.shot("scroll");
    assert_eq!(console.color(77, 75), "red");
    assert_eq!(console.color(84, 82), "red");
    assert_eq!(console.color(76, 75), "black");
    assert_eq!(console.color(77, 74), "black");
    assert_eq!(console.color(85, 75), "black");
    assert_eq!(console.color(16, 8), "green");
    assert_eq!(console.color(15, 8), "black");
    assert_eq!(console.color(16, 7), "black");
}

#[test]
fn sprites_appear_where_asked_with_frames_flips_and_pieces() {
    let each = vec![
        sprite(0, 0, 16, 16, 0),
        sprite(0, 0, 48, 16, 1),
        sprite(0, 0, 80, 16, 2),
        sprite(0, 1, 112, 16, 0),
        // Partly off each edge.
        sprite(0, 0, -4, 64, 0),
        sprite(0, 0, 40, -4, 0),
        sprite(0, 1, 248, 64, 0),
        sprite(0, 1, 64, 216, 0),
        // Wholly off screen: must not wrap into view.
        sprite(0, 1, -16, 96, 0),
        sprite(0, 1, 256, 96, 0),
        sprite(0, 1, 512 + 100, 96, 0),
        sprite(0, 1, 100, 224, 0),
        sprite(0, 1, 100, 256 + 96, 0),
        sprite(0, 1, 100, -256 + 96, 0),
        sprite(0, 1, 32767, 120, 0),
        sprite(0, 1, -32768, 120, 0),
        sprite(1, 0, 128, 64, 0),
        sprite(2, 0, 16, 160, 0),
        sprite(2, 0, 64, 160, 1),
        sprite(2, 0, 112, 160, 2),
        // Unknown image or frame: nothing.
        sprite(9, 0, 150, 120, 0),
        sprite(0, 7, 150, 120, 0),
    ];
    let console = start(vec![], each);
    console.shot("sprites");
    let quad =
        |x, y| [(x, y), (x + 8, y), (x, y + 8), (x + 8, y + 8)].map(|(x, y)| console.color(x, y));
    assert_eq!(quad(16, 16), ["red", "green", "blue", "white"]);
    assert_eq!(quad(48, 16), ["green", "red", "white", "blue"]);
    assert_eq!(quad(80, 16), ["blue", "white", "red", "green"]);
    assert_eq!(quad(112, 16), ["yellow"; 4]);
    // Exact position of the first one.
    assert_eq!(console.color(16, 16), "red");
    assert_eq!(console.color(15, 16), "black");
    assert_eq!(console.color(16, 15), "black");
    assert_eq!(console.color(31, 31), "white");
    assert_eq!(console.color(32, 31), "black");
    assert_eq!(console.color(31, 32), "black");
    // x = -4: the red quadrant keeps columns 0..4, green starts at 4.
    assert_eq!(console.color(3, 64), "red");
    assert_eq!(console.color(4, 64), "green");
    assert_eq!(console.color(11, 64), "green");
    assert_eq!(console.color(12, 64), "black");
    // y = -4: red keeps rows 0..4, blue follows.
    assert_eq!(console.color(40, 3), "red");
    assert_eq!(console.color(40, 4), "blue");
    assert_eq!(console.color(40, 12), "black");
    assert_eq!(console.color(255, 64), "yellow");
    assert_eq!(console.color(64, 223), "yellow");
    for (x, y) in [
        (0, 96),
        (255, 96),
        (100, 96),
        (100, 0),
        (100, 223),
        (0, 120),
        (255, 120),
    ] {
        assert_eq!(console.color(x, y), "black", "wrapped into {x},{y}");
    }
    assert_eq!(console.color(150, 120), "black");
    assert_eq!(console.color(128, 64), "magenta");
    assert_eq!(console.color(135, 71), "magenta");
    assert_eq!(console.color(136, 64), "black");
    // Three pieces; flipping mirrors their places too.
    let parts = |x, y| [(x, y), (x + 16, y), (x + 16, y + 8)].map(|(x, y)| console.color(x, y));
    assert_eq!(parts(16, 160), ["red", "green", "blue"]);
    assert_eq!(
        [(64, 160), (64, 168), (72, 160)].map(|(x, y)| console.color(x, y)),
        ["green", "blue", "red"]
    );
    assert_eq!(parts(112, 160), ["red", "blue", "green"]);
}

#[test]
fn earlier_sprites_and_priority_cells_are_in_front() {
    let over = 1 << 13;
    let setup = vec![
        set_cell(0, 4, 4, i32::from(CYAN)),
        set_cell(1, 5, 4, i32::from(CYAN)),
        set_cell(0, 4, 5, i32::from(CYAN) | over),
        set_cell(1, 5, 5, i32::from(CYAN) | over),
        // A priority cell behind covers an ordinary one in front.
        set_cell(0, 10, 4, i32::from(RED) | over),
        set_cell(1, 10, 4, i32::from(GREEN)),
    ];
    let each = vec![
        sprite(0, 1, 32, 32, 0),
        sprite(1, 0, 128, 32, 0),
        sprite(0, 1, 124, 32, 0),
    ];
    let console = start(setup, each);
    console.shot("priority");
    assert_eq!(cell(&console, 4, 4), "yellow", "sprite over back cell");
    assert_eq!(cell(&console, 5, 4), "yellow", "sprite over front cell");
    assert_eq!(
        cell(&console, 4, 5),
        "cyan",
        "priority back cell over sprite"
    );
    assert_eq!(
        cell(&console, 5, 5),
        "cyan",
        "priority front cell over sprite"
    );
    assert_eq!(cell(&console, 10, 4), "red");
    assert_eq!(console.color(130, 34), "magenta", "the earlier sprite");
    assert_eq!(console.color(126, 34), "yellow");
}

#[test]
fn colours_change_for_cells_and_sprites_and_fade_dims() {
    let setup = vec![set_cell(1, 1, 1, i32::from(RED))];
    // Sprites have palettes of their own, the first of them behind the 7 of cells.
    let changed = vec![
        set_cell(1, 1, 1, i32::from(RED)),
        set_color(1, [0, 0, 255]),
        set_color(7 * 16 + 1, [0, 255, 0]),
        set_color(176, [0, 0, 0]), // There is no such colour, and nothing is written.
    ];
    let each = vec![sprite(0, 0, 64, 64, 0)];
    let console = start(setup, each.clone());
    assert_eq!(cell(&console, 1, 1), "red");
    assert_eq!(console.color(64, 64), "red");
    let console = start(changed.clone(), each.clone());
    assert_eq!(cell(&console, 1, 1), "blue");
    assert_eq!(console.color(64, 64), "green");

    let level = |level| {
        let mut setup = changed.clone();
        setup.extend([set_color(0, [255, 255, 255]), fade(level)]);
        start(setup, each.clone()).pixel(200, 100)
    };
    assert_eq!(level(15), [255, 255, 255]);
    let half = level(7);
    assert!((100..150).contains(&half[0]), "{half:?}");
    assert_eq!(level(0), [0, 0, 0]);
}

#[test]
fn light_is_added_to_the_backdrop_cells_and_sprites() {
    let each = vec![sprite(0, 0, 64, 64, 0)];
    let lit = |level| {
        let setup = vec![set_cell(1, 1, 1, i32::from(RED)), fade(level)];
        let console = start(setup, each.clone());
        [
            console.pixel(200, 100),
            console.pixel(12, 12),
            console.pixel(66, 66),
        ]
    };
    let [backdrop, cell, sprite] = lit(15);
    assert_eq!(cell, sprite);
    for (before, after) in [backdrop, cell, sprite].into_iter().zip(lit(20)) {
        for (b, a) in before.into_iter().zip(after) {
            let more = i32::from(a) - i32::from(b);
            assert!(
                a == 255 || (70..100).contains(&more),
                "{before:?} {after:?}"
            );
        }
    }
    assert_eq!(lit(30), [[255; 3]; 3]);
    assert_eq!(lit(200), [[255; 3]; 3]);
}

#[test]
fn both_pads_read_in_the_portable_order() {
    // Cell (b, player) is lit when bit b of that player's pad is set.
    let mut each = Vec::new();
    for player in 0..2 {
        each.push(Stmt::Hal(
            Some(LocalId(0)),
            HalOp::Pad,
            vec![c(player, Ty::U8)],
        ));
        for bit in 0..8 {
            let set = cmp(
                CmpOp::Ne,
                Ty::U16,
                bin(BinOp::And, Ty::U16, local(0), c(1 << bit, Ty::U16)),
                c(0, Ty::U16),
            );
            each.push(Stmt::If(
                set,
                vec![set_cell(1, bit, player, i32::from(WHITE))],
                vec![set_cell(1, bit, player, 0)],
            ));
        }
    }
    let mut console = boot(&scene(vec![Ty::U16], vec![], each));
    console.run(10);
    let buttons = [
        Button::Up,
        Button::Down,
        Button::Left,
        Button::Right,
        Button::A,
        Button::B,
        Button::C,
        Button::Start,
    ];
    let held = |console: &Console, row| {
        (0..8)
            .filter(|&b| cell(console, b, row) == "white")
            .fold(0, |bits, b| bits | 1 << b)
    };
    for (i, button) in buttons.into_iter().enumerate() {
        let mut first = Pad::default();
        first.set(button, true);
        let mut second = Pad::default();
        second.set(buttons[7 - i], true);
        console.run_with(5, [first, second]);
        assert_eq!(held(&console, 0), 1 << i, "{button:?}");
        assert_eq!(held(&console, 1), 1 << (7 - i), "{button:?} on pad 2");
    }
    console.run(5);
    assert_eq!(held(&console, 0), 0);
}

#[test]
fn more_changed_rows_than_fit_one_blank_all_arrive() {
    // Fill both maps, then scroll to look at each screen.
    let mut setup = Vec::new();
    let (x, y) = (LocalId(0), LocalId(1));
    let color = bin(
        BinOp::Add,
        Ty::U16,
        bin(BinOp::Rem, Ty::U16, local(1), c(7, Ty::U16)),
        c(1, Ty::U16),
    );
    for layer in 0..2 {
        let color = if layer == 0 {
            c(i32::from(WHITE), Ty::U16)
        } else {
            color.clone()
        };
        // The front shows the row's colour in even columns only.
        let step = if layer == 0 { 1 } else { 2 };
        let put = Stmt::Hal(
            None,
            HalOp::SetCell,
            vec![c(layer, Ty::U8), local(x.0), local(y.0), color],
        );
        let mut inner = count_up(x.0, Ty::U16, 64, vec![put]);
        if let Stmt::Loop { step: s, .. } = &mut inner[1] {
            *s = vec![Stmt::SetLocal(
                x,
                bin(BinOp::Add, Ty::U16, local(x.0), c(step, Ty::U16)),
            )];
        }
        setup.extend(count_up(y.0, Ty::U16, 32, inner.to_vec()));
    }
    let mut console = boot(&scene(vec![Ty::U16, Ty::U16], setup, vec![]));
    console.run(30);
    console.shot("full_maps");
    let colors = ["red", "green", "blue", "white", "yellow", "cyan", "magenta"];
    for row in 0..28 {
        for column in 0..32 {
            let want = if column % 2 == 0 {
                colors[row as usize % 7]
            } else {
                "white"
            };
            assert_eq!(cell(&console, column, row), want, "cell {column},{row}");
        }
    }
}

#[test]
fn end_frame_counts_the_blanks_that_passed() {
    // Row 0 shows the result of the frame after the long computation, row 1 of
    // the frame before it; cell n lit means n blanks.
    let show = |row| {
        let cell = |v| {
            Stmt::Hal(
                None,
                HalOp::SetCell,
                vec![c(1, Ty::U8), local(0), c(row, Ty::U16), c(v, Ty::U16)],
            )
        };
        cell(i32::from(WHITE))
    };
    let end = Stmt::Hal(Some(LocalId(0)), HalOp::EndFrame, vec![]);
    let mut spin = count_up(
        2,
        Ty::I32,
        12_000,
        vec![Stmt::SetLocal(
            LocalId(1),
            bin(BinOp::Add, Ty::I32, local(1), local(2)),
        )],
    )
    .to_vec();
    let mut setup = vec![end.clone(), end.clone(), end.clone(), end.clone(), show(1)];
    setup.push(Stmt::SetLocal(LocalId(1), c(0, Ty::I32)));
    setup.append(&mut spin);
    setup.extend([end, show(0)]);
    let mut console = boot(&scene(vec![Ty::U16, Ty::I32, Ty::I32], setup, vec![]));
    console.run(60);
    console.shot("end_frame");
    let lit = |row| (0..32).find(|&n| cell(&console, n, row) == "white");
    assert_eq!(lit(1), Some(1), "on time");
    let late = lit(0).expect("a count");
    assert!(late > 1, "a long frame took {late}");
}

#[test]
fn different_rows_every_frame_are_never_lost() {
    // For 24 frames, fill some rows of both layers with that frame's colour,
    // with the palette changing too; the last colour written must be shown.
    const FRAMES: i32 = 24;
    let (frame, row, column) = (LocalId(0), LocalId(1), LocalId(2));
    let u16_of = |v: i32| c(v, Ty::U16);
    let chosen = |layer: i32| {
        // (row + frame * (3 + layer)) % 5 < 2
        let mixed = bin(
            BinOp::Add,
            Ty::U16,
            local(1),
            bin(BinOp::Mul, Ty::U16, local(0), u16_of(3 + layer)),
        );
        cmp(
            CmpOp::Lt,
            Ty::U16,
            bin(BinOp::Rem, Ty::U16, mixed, u16_of(5)),
            u16_of(2),
        )
    };
    let color = bin(
        BinOp::Add,
        Ty::U16,
        bin(BinOp::Rem, Ty::U16, local(0), u16_of(7)),
        u16_of(1),
    );
    let mut rows = Vec::new();
    for layer in 0..2 {
        // The back fills odd columns, the front even ones.
        let put = Stmt::Hal(
            None,
            HalOp::SetCell,
            vec![
                c(layer, Ty::U8),
                local(column.0),
                local(row.0),
                color.clone(),
            ],
        );
        let cells = vec![
            Stmt::SetLocal(column, u16_of(1 - layer)),
            Stmt::Loop {
                cond: Some(cmp(CmpOp::Lt, Ty::U16, local(column.0), u16_of(64))),
                body: vec![put],
                step: vec![Stmt::SetLocal(
                    column,
                    bin(BinOp::Add, Ty::U16, local(column.0), u16_of(2)),
                )],
            },
        ];
        rows.push(Stmt::If(chosen(layer), cells, vec![]));
    }
    let mut body = count_up(row.0, Ty::U16, 32, rows).to_vec();
    body.push(set_color(20, [0, 0, 0]));
    body.push(end_frame());
    let setup = count_up(frame.0, Ty::U16, FRAMES, body).to_vec();
    let mut console = boot(&scene(vec![Ty::U16; 3], setup, vec![]));
    console.run(500);
    console.shot("changing_rows");
    let colors = ["red", "green", "blue", "white", "yellow", "cyan", "magenta"];
    for layer in 0..2 {
        for row in 0..28 {
            let last = (0..FRAMES).rev().find(|f| (row + f * (3 + layer)) % 5 < 2);
            let want = last.map_or("black", |f| colors[(f % 7) as usize]);
            for x in [1 - layer, 31 - layer] {
                assert_eq!(cell(&console, x as u32, row as u32), want, "{x},{row}");
            }
        }
    }
}
