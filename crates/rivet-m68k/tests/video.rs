//! The picture: backdrop, playfields, sprites, priority, palette and fade.

mod console;

use console::*;
use rivet_mir::{HalOp, Target};

/// Runs `once` and then repeats `every` frame: sprites last one frame.
fn still_with(once: Vec<rivet_mir::Stmt>, mut every: Vec<rivet_mir::Stmt>, name: &str) -> Console {
    let mut body = once;
    every.push(end_frame());
    body.push(forever(every));
    let mut console = Console::boot(&program(Vec::new(), Vec::new(), body));
    console.run(BOOT, 0);
    console.shot(name);
    console
}

fn still(body: Vec<rivet_mir::Stmt>, name: &str) -> Console {
    still_with(body, Vec::new(), name)
}

#[test]
fn backdrop_takes_colour_zero() {
    let console = still(vec![color(0, BLUE)], "backdrop");
    for (x, y) in [(0, 0), (319, 223), (160, 100)] {
        assert_eq!(console.hue(x, y), BLUE);
    }
}

#[test]
fn both_layers_and_their_order() {
    let yellow = Target::MegaDrive.cell(1, 1);
    let console = still(
        vec![
            cell(BACK, 2, 3, 1),
            cell(FRONT, 5, 3, 2),
            cell(BACK, 7, 3, 3),
            cell(FRONT, 7, 3, 4),
            cell(FRONT, 9, 3, yellow),
            // Coordinates wrap at 64 and 32.
            cell(BACK, 64 + 11, 32 + 3, 3),
        ],
        "layers",
    );
    assert_eq!(console.hue(2 * 8 + 4, 3 * 8 + 4), RED);
    assert_eq!(console.hue(5 * 8, 3 * 8), GREEN);
    assert_eq!(console.hue(5 * 8 + 7, 3 * 8 + 7), GREEN);
    assert_eq!(
        console.hue(7 * 8 + 4, 3 * 8 + 4),
        WHITE,
        "front covers back"
    );
    assert_eq!(console.hue(9 * 8 + 4, 3 * 8 + 4), YELLOW, "palette 1");
    assert_eq!(console.hue(11 * 8 + 4, 3 * 8 + 4), BLUE, "wrapped");
    assert_eq!(console.hue(6 * 8 + 4, 3 * 8 + 4), BLACK);
    assert_eq!(console.hue(5 * 8 - 1, 3 * 8), BLACK);
}

#[test]
fn scrolling_moves_the_picture_against_the_coordinates() {
    let console = still(
        vec![
            cell(FRONT, 5, 3, 1),
            cell(BACK, 5, 8, 2),
            hal(HalOp::Scroll, vec![u8c(FRONT), i16c(8), i16c(16)]),
            hal(HalOp::Scroll, vec![u8c(BACK), i16c(-24), i16c(-8)]),
        ],
        "scroll",
    );
    assert_eq!(console.hue(4 * 8 + 4, 8 + 4), RED);
    assert_eq!(console.hue(5 * 8 + 4, 3 * 8 + 4), BLACK);
    assert_eq!(console.hue(8 * 8 + 4, 9 * 8 + 4), GREEN);
}

#[test]
fn sprites_flip_animate_overlap_and_clip() {
    let console = still_with(
        Vec::new(),
        vec![
            sprite(0, 0, 8, 8, 0),
            sprite(0, 0, 24, 8, 1),
            sprite(0, 0, 40, 8, 2),
            sprite(0, 0, 56, 8, 3),
            sprite(0, 1, 72, 8, 0),
            sprite(1, 0, 8, 32, 0),
            sprite(1, 0, 40, 32, 1),
            // The earlier of two sprites is on top.
            sprite(2, 0, 100, 100, 0),
            sprite(0, 1, 104, 100, 0),
            // Partly and wholly off the screen.
            sprite(2, 0, -4, 60, 0),
            sprite(2, 0, 316, 220, 0),
            sprite(2, 0, 400, 8, 0),
            sprite(2, 0, -32768, 8, 0),
            sprite(2, 0, 32767, 32767, 0),
        ],
        "sprites",
    );
    let quarters = |x: usize, y: usize| {
        [(1, 1), (6, 1), (1, 6), (6, 6)].map(|(dx, dy)| console.hue(x + dx, y + dy))
    };
    assert_eq!(quarters(8, 8), [RED, GREEN, BLUE, WHITE]);
    assert_eq!(quarters(24, 8), [GREEN, RED, WHITE, BLUE], "flip x");
    assert_eq!(quarters(40, 8), [BLUE, WHITE, RED, GREEN], "flip y");
    assert_eq!(quarters(56, 8), [WHITE, BLUE, GREEN, RED], "flip both");
    assert_eq!(quarters(72, 8), [GREEN; 4], "frame 1");
    assert_eq!([console.hue(12, 36), console.hue(20, 36)], [RED, GREEN]);
    assert_eq!([console.hue(44, 36), console.hue(52, 36)], [GREEN, RED]);
    assert_eq!(console.hue(106, 104), BLUE, "first sprite on top");
    assert_eq!(console.hue(110, 104), GREEN);
    assert_eq!(console.hue(0, 64), BLUE);
    assert_eq!(console.hue(4, 64), BLACK);
    assert_eq!(console.hue(319, 223), BLUE);
    assert_eq!(console.hue(2, 10), BLACK);
}

#[test]
fn priority_bit_puts_cells_above_sprites() {
    let over = Target::MegaDrive.cell(1, 0) | Target::MegaDrive.cell_over_sprites();
    let green_over = Target::MegaDrive.cell(2, 0) | Target::MegaDrive.cell_over_sprites();
    let console = still_with(
        vec![
            cell(FRONT, 2, 2, 1),
            cell(BACK, 4, 2, 1),
            cell(FRONT, 6, 2, over),
            cell(BACK, 8, 2, over),
            cell(FRONT, 10, 2, 1),
            cell(BACK, 10, 2, green_over),
        ],
        vec![
            sprite(2, 0, 16, 16, 0),
            sprite(2, 0, 32, 16, 0),
            sprite(2, 0, 48, 16, 0),
            sprite(2, 0, 64, 16, 0),
        ],
        "priority",
    );
    let at = |column: usize| console.hue(column * 8 + 4, 2 * 8 + 4);
    assert_eq!(at(2), BLUE, "sprite over front");
    assert_eq!(at(4), BLUE, "sprite over back");
    assert_eq!(at(6), RED, "front over-sprite cell");
    assert_eq!(at(8), RED, "back over-sprite cell");
    assert_eq!(at(10), GREEN, "back over-sprite cell covers plain front");
}

#[test]
fn a_frame_without_sprites_hides_the_old_ones() {
    let body = vec![
        sprite(2, 0, 50, 50, 0),
        sprite(2, 0, 70, 50, 0),
        end_frame(),
        end_frame(),
        sprite(2, 0, 90, 50, 0),
        forever(vec![end_frame()]),
    ];
    let mut console = Console::boot(&program(Vec::new(), Vec::new(), body));
    console.run(BOOT, 0);
    assert_eq!(console.hue(54, 54), BLACK);
    assert_eq!(console.hue(74, 54), BLACK);
    assert_eq!(console.hue(94, 54), BLACK);
}

#[test]
fn only_eighty_sprites_are_taken() {
    let mut body = Vec::new();
    for i in 0..90 {
        body.push(sprite(2, 0, (i % 15) * 16, (i / 15) * 16 + 8, 0));
    }
    body.push(forever(vec![end_frame()]));
    // One frame's list only: the forever loop empties it, so hold it.
    body.pop();
    body.push(end_frame());
    body.push(forever(Vec::new()));
    let mut console = Console::boot(&program(Vec::new(), Vec::new(), body));
    console.run(BOOT, 0);
    console.shot("eighty");
    let shown = (0..90)
        .filter(|i| console.hue((i % 15) * 16 + 4, (i / 15) * 16 + 12) == BLUE)
        .count();
    assert_eq!(shown, 80);
}

#[test]
fn light_is_added_above_full_brightness() {
    let lit = |level| {
        let body = vec![
            cell(FRONT, 1, 1, 1),
            hal(HalOp::Fade, vec![u8c(level)]),
            forever(vec![end_frame()]),
        ];
        let mut console = Console::boot(&program(Vec::new(), Vec::new(), body));
        console.run(BOOT, 0);
        [console.pixel(100, 100), console.pixel(12, 12)]
    };
    let (full, more, white) = (lit(15), lit(20), lit(30));
    for (f, m) in full.as_flattened().iter().zip(more.as_flattened()) {
        assert!(m > f || *f == white[0][0], "{full:?} {more:?}");
    }
    assert!(
        white
            .as_flattened()
            .iter()
            .all(|part| *part == white[0][0] && *part > 230)
    );
    assert_eq!(lit(200), white);
}

#[test]
fn palette_changes_and_fades() {
    // Fade level and colours follow the pad.
    let pad = rivet_mir::Stmt::Hal(Some(rivet_mir::LocalId(0)), HalOp::Pad, vec![u8c(0)]);
    let body = vec![
        cell(FRONT, 1, 1, 1),
        color(0, WHITE),
        forever(vec![
            pad,
            rivet_mir::Stmt::If(
                compare(rivet_mir::CmpOp::Eq, rivet_mir::Ty::U16, local(0), u16c(1)),
                vec![color(1, GREEN)],
                Vec::new(),
            ),
            rivet_mir::Stmt::If(
                compare(rivet_mir::CmpOp::Eq, rivet_mir::Ty::U16, local(0), u16c(2)),
                vec![hal(HalOp::Fade, vec![u8c(7)])],
                Vec::new(),
            ),
            rivet_mir::Stmt::If(
                compare(rivet_mir::CmpOp::Eq, rivet_mir::Ty::U16, local(0), u16c(4)),
                vec![hal(HalOp::Fade, vec![u8c(0)])],
                Vec::new(),
            ),
            rivet_mir::Stmt::If(
                compare(rivet_mir::CmpOp::Eq, rivet_mir::Ty::U16, local(0), u16c(8)),
                vec![hal(HalOp::Fade, vec![u8c(15)])],
                Vec::new(),
            ),
            end_frame(),
        ]),
    ];
    let locals = vec![rivet_mir::Ty::U16];
    let mut console = Console::boot(&program(locals, Vec::new(), body));
    console.run(BOOT, 0);
    assert_eq!(console.hue(12, 12), RED);
    let full = console.pixel(100, 100);
    console.run(4, 1);
    assert_eq!(console.hue(12, 12), GREEN);
    console.run(4, 2);
    let half = console.pixel(100, 100);
    console.shot("half_fade");
    for (h, f) in half.iter().zip(full) {
        assert!(u32::from(*h) * 3 > u32::from(f) && u32::from(*h) * 3 < u32::from(f) * 2);
    }
    console.run(4, 4);
    assert_eq!(console.pixel(100, 100), [0, 0, 0]);
    assert_eq!(console.pixel(12, 12), [0, 0, 0]);
    console.run(4, 8);
    assert_eq!(console.pixel(100, 100), full);
}
