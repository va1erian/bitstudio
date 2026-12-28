//! The software picture, on hand-built programs.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::assets::{Piece, SpriteImage};
use rivet_mir::{Expr, HalOp, LocalId, Stmt, Target, Ty};

const BACKDROP: [u8; 4] = [0, 0, 0, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// Tiles 1..=3 are solid in colours 1..=3; tile 4 is colour 1 in its top-left
/// pixel only; tiles 5..=8 are solid 1, 2, 3, 4 (a 2x2 sprite piece).
fn tiles() -> Vec<u8> {
    let mut tiles = vec![0; 32];
    for color in 1..=3u8 {
        tiles.extend([color * 0x11; 32]);
    }
    let mut dot = [0; 32];
    dot[0] = 0x10;
    tiles.extend(dot);
    for color in 1..=4u8 {
        tiles.extend([color * 0x11; 32]);
    }
    tiles
}

fn sprite(width: u8, height: u8, pieces: &[(u8, u8, u8, u8, u16)]) -> SpriteImage {
    let pieces = pieces
        .iter()
        .map(|&(dx, dy, w, h, tile)| Piece { dx, dy, w, h, tile });
    SpriteImage {
        width,
        height,
        palette: 0,
        frames: vec![pieces.collect()],
    }
}

/// The picture after one frame of `body`.
fn show(body: Vec<Stmt>) -> Vec<u8> {
    let mut program = once(&[Ty::U16], body);
    let color = |rgb| Target::Pc.color(rgb);
    let mut palette = vec![0; 64];
    palette[1..5].copy_from_slice(&[
        color([255, 0, 0]),
        color([0, 255, 0]),
        color([0, 0, 255]),
        color([255, 255, 255]),
    ]);
    // Palette 1, colour 1 is blue.
    palette[17] = color([0, 0, 255]);
    program.assets.palette = palette;
    program.assets.tiles = tiles();
    program.assets.sprites = vec![
        // 0: a solid red 8x8.
        sprite(8, 8, &[(0, 0, 1, 1, 1)]),
        // 1: a solid green 8x8.
        sprite(8, 8, &[(0, 0, 1, 1, 2)]),
        // 2: a 16x16 piece of four colours, column-major.
        sprite(16, 16, &[(0, 0, 2, 2, 5)]),
        // 3: a 16x8 of two pieces: the dot, then solid green.
        sprite(16, 8, &[(0, 0, 1, 1, 4), (8, 0, 1, 1, 2)]),
    ];
    let mut vm = machine(&program);
    step(&mut vm);
    assert_eq!(vm.size(), (320, 224));
    vm.picture().to_vec()
}

fn pixel(picture: &[u8], x: usize, y: usize) -> [u8; 4] {
    let at = (y * 320 + x) * 4;
    picture[at..at + 4].try_into().expect("four bytes")
}

fn cell(layer: i32, x: i32, y: i32, value: u16) -> Stmt {
    hal(HalOp::SetCell, &[layer, x, y, i32::from(value)])
}

fn put(image: i32, x: i32, y: i32, flags: i32) -> Stmt {
    hal(HalOp::Sprite, &[image, 0, x, y, flags])
}

fn tile(n: u16) -> u16 {
    Target::Pc.cell(n, 0)
}

#[test]
fn an_empty_picture_is_the_backdrop_colour() {
    let picture = show(Vec::new());
    assert_eq!(picture.len(), 320 * 224 * 4);
    assert!(picture.as_chunks::<4>().0.iter().all(|&p| p == BACKDROP));
    let picture = show(vec![hal(HalOp::SetColor, &[0, 31])]);
    assert!(picture.as_chunks::<4>().0.iter().all(|&p| p == RED));
}

#[test]
fn cells_show_on_both_layers_and_front_covers_back() {
    let picture = show(vec![
        cell(0, 0, 0, tile(1)),
        cell(0, 1, 0, tile(1)),
        cell(1, 1, 0, tile(2)),
        // A front cell with transparent pixels lets the back through.
        cell(0, 2, 0, tile(3)),
        cell(1, 2, 0, tile(4)),
    ]);
    assert_eq!(pixel(&picture, 7, 7), RED);
    assert_eq!(pixel(&picture, 8, 0), GREEN);
    assert_eq!(pixel(&picture, 16, 0), RED);
    assert_eq!(pixel(&picture, 17, 0), BLUE);
    assert_eq!(pixel(&picture, 0, 8), BACKDROP);
}

/// A sprite over cells is over all of them, but which of two sprites is on top is up to
/// their order alone. That is so on both consoles.
#[test]
fn a_sprite_over_cells_is_still_behind_earlier_sprites() {
    let over = |image, x| hal(HalOp::SpriteOver, &[image, 0, x, 0, 0]);
    let above = tile(3) | Target::Pc.cell_over_sprites();
    let picture = show(vec![
        // Red behind a cell, red over one, and green in front of it on another.
        cell(1, 0, 0, above),
        put(0, 0, 0, 0),
        cell(0, 2, 0, above),
        cell(1, 2, 0, above),
        over(0, 16),
        put(1, 32, 0, 0),
        over(0, 32),
        // The same with a cell above: it hides the green one, and nothing is over that.
        cell(1, 6, 0, above),
        put(1, 48, 0, 0),
        over(0, 48),
    ]);
    let seen = [0, 16, 32, 48].map(|x| pixel(&picture, x, 0));
    assert_eq!(seen, [BLUE, RED, GREEN, BLUE]);
}

#[test]
fn cell_palette_and_flip_bits_apply() {
    let flip_x = Target::Pc.cell_flip_x();
    let flip_y = Target::Pc.cell_flip_y();
    let picture = show(vec![
        cell(0, 0, 0, tile(4) | flip_x),
        cell(0, 1, 0, tile(4) | flip_y),
        cell(0, 2, 0, Target::Pc.cell(1, 1)),
        // A tile that was never loaded is blank.
        cell(0, 3, 0, tile(1000)),
    ]);
    assert_eq!(pixel(&picture, 7, 0), RED);
    assert_eq!(pixel(&picture, 0, 0), BACKDROP);
    assert_eq!(pixel(&picture, 8, 7), RED);
    assert_eq!(pixel(&picture, 16, 0), BLUE);
    assert_eq!(pixel(&picture, 24, 0), BACKDROP);
}

#[test]
fn cells_wrap_and_can_be_read_back() {
    let picture = show(vec![
        cell(0, 64 + 2, 32 + 1, tile(2)),
        Stmt::Hal(
            Some(LocalId(0)),
            HalOp::GetCell,
            vec![c(0, Ty::U8), c(2, Ty::U16), c(1, Ty::U16)],
        ),
        Stmt::Hal(
            None,
            HalOp::SetCell,
            vec![
                c(1, Ty::U8),
                c(0, Ty::U16),
                c(0, Ty::U16),
                Expr::Local(LocalId(0)),
            ],
        ),
    ]);
    assert_eq!(pixel(&picture, 16, 8), GREEN);
    assert_eq!(pixel(&picture, 0, 0), GREEN);
}

#[test]
fn scrolling_gives_the_map_pixel_at_the_corner() {
    let body = |x, y| {
        vec![
            cell(0, 2, 2, tile(1)),
            hal(HalOp::Scroll, &[0, x, y]),
            // The other layer keeps its own scroll.
            cell(1, 5, 0, tile(2)),
        ]
    };
    // A larger x moves the picture left, a larger y moves it up.
    let picture = show(body(10, 4));
    assert_eq!(pixel(&picture, 6, 12), RED);
    assert_eq!(pixel(&picture, 13, 19), RED);
    assert_eq!(pixel(&picture, 14, 19), BACKDROP);
    assert_eq!(pixel(&picture, 5, 12), BACKDROP);
    assert_eq!(pixel(&picture, 40, 0), GREEN);
    // Negative scroll, and wrapping at 512x256.
    let picture = show(body(-10, -4));
    assert_eq!(pixel(&picture, 26, 20), RED);
    let picture = show(body(512 + 10, 256 + 4));
    assert_eq!(pixel(&picture, 6, 12), RED);
}

#[test]
fn priority_runs_from_over_cells_through_sprites_to_the_backdrop() {
    let over = Target::Pc.cell_over_sprites();
    let picture = show(vec![
        // Column 0: a sprite over normal cells of both layers.
        cell(0, 0, 0, tile(2)),
        cell(1, 0, 0, tile(3)),
        put(0, 0, 0, 0),
        // Column 1: a back over-sprites cell beats the sprite and front.
        cell(0, 1, 0, tile(2) | over),
        cell(1, 1, 0, tile(3)),
        put(0, 8, 0, 0),
        // Column 2: front over beats back over.
        cell(0, 2, 0, tile(2) | over),
        cell(1, 2, 0, tile(3) | over),
        put(0, 16, 0, 0),
        // Column 3: a transparent over cell shows the sprite.
        cell(1, 3, 0, tile(4) | over),
        put(1, 24, 0, 0),
    ]);
    assert_eq!(pixel(&picture, 0, 0), RED);
    assert_eq!(pixel(&picture, 8, 0), GREEN);
    assert_eq!(pixel(&picture, 16, 0), BLUE);
    assert_eq!(pixel(&picture, 24, 0), RED);
    assert_eq!(pixel(&picture, 25, 0), GREEN);
}

#[test]
fn earlier_sprites_cover_later_ones() {
    let picture = show(vec![put(0, 20, 20, 0), put(1, 24, 20, 0)]);
    assert_eq!(pixel(&picture, 20, 20), RED);
    assert_eq!(pixel(&picture, 26, 20), RED);
    assert_eq!(pixel(&picture, 30, 20), GREEN);
}

#[test]
fn sprite_pieces_are_column_major_and_flip() {
    // Top-left, bottom-left, top-right and bottom-right quadrants.
    let quadrants = |flags| {
        let picture = show(vec![put(2, 0, 0, flags)]);
        [(0, 0), (0, 15), (15, 0), (15, 15)].map(|(x, y)| pixel(&picture, x, y))
    };
    assert_eq!(quadrants(0), [RED, GREEN, BLUE, WHITE]);
    assert_eq!(quadrants(1), [BLUE, WHITE, RED, GREEN]);
    assert_eq!(quadrants(2), [GREEN, RED, WHITE, BLUE]);
    assert_eq!(quadrants(3), [WHITE, BLUE, GREEN, RED]);
}

#[test]
fn flipping_mirrors_piece_positions_and_pixels() {
    let picture = show(vec![put(3, 0, 0, 0), put(3, 0, 16, 1), put(3, 0, 32, 2)]);
    assert_eq!(pixel(&picture, 0, 0), RED);
    assert_eq!(pixel(&picture, 8, 0), GREEN);
    assert_eq!(pixel(&picture, 0, 16), GREEN);
    assert_eq!(pixel(&picture, 15, 16), RED);
    assert_eq!(pixel(&picture, 8, 16), BACKDROP);
    assert_eq!(pixel(&picture, 0, 39), RED);
}

#[test]
fn sprites_are_clipped_at_the_edges() {
    let picture = show(vec![
        put(0, -4, -4, 0),
        put(1, 316, 220, 0),
        put(0, -32768, 0, 0),
        put(0, 32767, 0, 0),
    ]);
    assert_eq!(pixel(&picture, 3, 3), RED);
    assert_eq!(pixel(&picture, 4, 4), BACKDROP);
    assert_eq!(pixel(&picture, 319, 223), GREEN);
    assert_eq!(pixel(&picture, 315, 219), BACKDROP);
}

#[test]
fn only_eighty_pieces_are_shown_and_off_screen_ones_do_not_count() {
    let mut body = vec![put(0, -8, 0, 0); 90];
    body.extend((0..80).map(|i| put(0, (i % 40) * 8, (i / 40) * 8, 0)));
    body.push(put(1, 0, 100, 0));
    let picture = show(body);
    assert_eq!(pixel(&picture, 312, 8), RED);
    assert_eq!(pixel(&picture, 0, 100), BACKDROP);
}

#[test]
fn sprites_last_one_frame() {
    let mut program = once(&[], vec![put(0, 0, 0, 0), end_frame()]);
    program.assets.palette = vec![0, 31];
    program.assets.tiles = tiles();
    program.assets.sprites = vec![sprite(8, 8, &[(0, 0, 1, 1, 1)])];
    let mut vm = machine(&program);
    step(&mut vm);
    assert_eq!(pixel(vm.picture(), 0, 0), RED);
    step(&mut vm);
    assert_eq!(pixel(vm.picture(), 0, 0), BACKDROP);
}

#[test]
fn fade_scales_brightness() {
    let white = hal(HalOp::SetColor, &[0, 0x7FFF]);
    let at = |level| {
        let body = vec![white.clone(), hal(HalOp::Fade, &[level])];
        pixel(&show(body), 100, 100)
    };
    assert_eq!(at(15), WHITE);
    assert_eq!(at(0), BACKDROP);
    assert_eq!(at(5), [85, 85, 85, 255]);
    assert_eq!(at(200), WHITE);
}

#[test]
fn fade_above_full_brightness_adds_light() {
    let red = hal(HalOp::SetColor, &[0, 0x001F]);
    let at = |level| {
        let body = vec![red.clone(), hal(HalOp::Fade, &[level])];
        pixel(&show(body), 100, 100)
    };
    assert_eq!(at(15), [255, 0, 0, 255]);
    assert_eq!(at(20), [255, 85, 85, 255]);
    assert_eq!(at(30), WHITE);
    assert_eq!(at(31), WHITE);
}
