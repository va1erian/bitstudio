//! Hand-made graphics in the Super Nintendo's formats.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use rivet_mir::assets::{Assets, Piece, SpriteImage};
use rivet_mir::{HalOp, Stmt, Target, Ty};

use super::program::c;

/// A planar 4bpp tile from the colour index of each pixel.
pub fn tile(pixel: impl Fn(u32, u32) -> u8) -> [u8; 32] {
    let mut out = [0; 32];
    for y in 0..8 {
        for x in 0..8 {
            let value = pixel(x, y);
            for plane in 0..4 {
                let at = (plane / 2) * 16 + y * 2 + plane % 2;
                out[at as usize] |= ((value >> plane) & 1) << (7 - x);
            }
        }
    }
    out
}

pub const RED: u8 = 1;
pub const GREEN: u8 = 2;
pub const BLUE: u8 = 3;
pub const WHITE: u8 = 4;
pub const YELLOW: u8 = 5;
pub const CYAN: u8 = 6;
pub const MAGENTA: u8 = 7;

const COLORS: [[u8; 3]; 8] = [
    [0, 0, 0],
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 255],
    [255, 255, 0],
    [0, 255, 255],
    [255, 0, 255],
];

/// Background tiles: 0 blank, 1-7 solid colours 1-7, 8 red left half and green
/// right half, 9 blue top row only.
fn background() -> Vec<u8> {
    let mut tiles = Vec::new();
    for color in 0..8 {
        tiles.extend(tile(|_, _| color));
    }
    tiles.extend(tile(|x, _| if x < 4 { RED } else { GREEN }));
    tiles.extend(tile(|_, y| if y == 0 { BLUE } else { 0 }));
    tiles
}

/// A 16x16 picture at tiles `n`, `n+1`, `n+16`, `n+17` with a colour per
/// quadrant.
fn quadrants(sheet: &mut [u8], n: usize, colors: [u8; 4]) {
    for (i, at) in [n, n + 1, n + 16, n + 17].into_iter().enumerate() {
        sheet[at * 32..at * 32 + 32].copy_from_slice(&tile(|_, _| colors[i]));
    }
}

fn piece(dx: u8, dy: u8, w: u8, tile: u16) -> Piece {
    Piece {
        dx,
        dy,
        w,
        h: w,
        tile,
    }
}

/// The palette of all sprites, which has the colours of palette 0 too.
const SPRITE_PALETTE: usize = Target::Snes.sprite_palettes().start;

/// Sprite images:
/// 0: 16x16, two frames: quadrants red, green, blue, white; then all yellow.
/// 1: 8x8 magenta.
/// 2: 24x16 of a red 16x16 piece and two 8x8 pieces, green above blue.
pub fn assets() -> Assets {
    let mut sheet = vec![0; 64 * 32];
    quadrants(&mut sheet, 0, [RED, GREEN, BLUE, WHITE]);
    quadrants(&mut sheet, 2, [YELLOW; 4]);
    quadrants(&mut sheet, 4, [RED; 4]);
    for (n, color) in [(6, MAGENTA), (7, GREEN), (8, BLUE)] {
        sheet[n * 32..n * 32 + 32].copy_from_slice(&tile(|_, _| color));
    }
    let image = |width, height, frames| SpriteImage {
        width,
        height,
        palette: SPRITE_PALETTE as u8,
        frames,
    };
    let mut palette: Vec<u16> = COLORS.map(|c| Target::Snes.color(c)).to_vec();
    palette.resize(Target::Snes.colors(), 0);
    palette.copy_within(..16, 16 * SPRITE_PALETTE);
    Assets {
        stages: Vec::new(),
        tiles: background(),
        sprite_tiles: sheet,
        palette,
        sprites: vec![
            image(
                16,
                16,
                vec![vec![piece(0, 0, 2, 0)], vec![piece(0, 0, 2, 2)]],
            ),
            image(8, 8, vec![vec![piece(0, 0, 1, 6)]]),
            image(
                24,
                16,
                vec![vec![
                    piece(0, 0, 2, 4),
                    piece(16, 0, 1, 7),
                    piece(16, 8, 1, 8),
                ]],
            ),
        ],
        ..Assets::default()
    }
}

fn hal(op: HalOp, args: &[(i32, Ty)]) -> Stmt {
    let args = args.iter().map(|&(v, t)| c(v, t)).collect();
    Stmt::Hal(None, op, args)
}

pub fn set_cell(layer: i32, x: i32, y: i32, cell: i32) -> Stmt {
    use Ty::{U8, U16};
    hal(
        HalOp::SetCell,
        &[(layer, U8), (x, U16), (y, U16), (cell, U16)],
    )
}

pub fn sprite(image: i32, frame: i32, x: i32, y: i32, flags: i32) -> Stmt {
    use Ty::{I16, U8};
    hal(
        HalOp::Sprite,
        &[(image, U8), (frame, U8), (x, I16), (y, I16), (flags, U8)],
    )
}

pub fn scroll(layer: i32, x: i32, y: i32) -> Stmt {
    use Ty::{I16, U8};
    hal(HalOp::Scroll, &[(layer, U8), (x, I16), (y, I16)])
}

pub fn set_color(index: i32, color: [u8; 3]) -> Stmt {
    let color = i32::from(Target::Snes.color(color));
    hal(HalOp::SetColor, &[(index, Ty::U8), (color, Ty::U16)])
}

pub fn fade(level: i32) -> Stmt {
    hal(HalOp::Fade, &[(level, Ty::U8)])
}

pub fn end_frame() -> Stmt {
    Stmt::Hal(None, HalOp::EndFrame, vec![])
}
