//! A picture on a Mega Drive: the back plane with four palettes, half as bright where that
//! is better, and sprites in front of it that change the light of single pixels
//! (`shades.rs`).

use rivet_mir::Target;

use super::colors::Choice;
use super::dither::diffuse;
use super::memory::{Free, Upload, too_many};
use super::palettes::{Fixed, PIECE, Plan, Tiles, search};
use super::shades::{HIGHLIGHT, NORMAL, SHADOW, choices, native, native_levels, parts};
use super::{Converted, Kept, SIDE, Screen, is_black};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::sheet::PALETTE_COLORS;

/// What a picture may have of video memory, in tiles: all but the front plane at `$C000`,
/// the sprite list and the scroll at `$D800`, and the back plane at `$E000`
/// (`docs/architecture.md`, "Memory maps"). Tile 0 is blank.
const OPEN: [std::ops::Range<usize>; 3] = [1..0x600, 0x680..0x6C0, 0x780..0x800];
const SPRITE_LIST: usize = 0xD800 / TILE_BYTES;
const BACK_PLANE: usize = 0xE000 / TILE_BYTES;

/// The most sprites on the screen (Genesis Software Manual, "Sprites", with 40 cells). Ten
/// of ours, side by side, are all that a line can have in pixels, 320, and half of what it
/// can have in number.
const MOST_SPRITES: usize = 80;
/// The bytes of one in the list.
const SPRITE_BYTES: usize = 8;
/// Where the corner of the screen is for sprites.
const ORIGIN: usize = 128;
/// The colours of the last palette with which sprites light up and darken.
const LIGHTENS: u8 = 14;
const DARKENS: u8 = 15;
const LAST_PALETTE: u16 = 3;

/// The columns of a plane, and the rows of it that are on the screen.
const PLANE: (usize, usize) = (64, 28);
/// A cell in front. Without it, it leaves what is there in shadow.
const PRIORITY: u16 = 1 << 15;

pub(super) fn convert(screen: &Screen, kept: &Kept) -> Result<Converted, AssetError> {
    let fixed = fixed(kept);
    let tiles = screen.tiles_of(&screen.pixels);
    let blank: Vec<bool> = tiles.iter().map(is_black).collect();
    let mut free = Free::new(OPEN, &kept.tiles);
    let wanted = blank.iter().filter(|&&blank| !blank).count();
    let rooms = rooms_for_pieces(&mut free, wanted)?;
    let tiles = Tiles {
        columns: screen.columns,
        all: &tiles,
    };
    let plan = search(&tiles, &fixed, rooms.len());
    let codes = screen.tiles_of(&mixed(screen, &plan, &blank));

    let mut upload = Upload::default();
    let places = free.take(wanted)?;
    let mut places = places.into_iter();
    let mut cells = vec![PRIORITY; PLANE.0 * PLANE.1];
    for (number, (codes, look)) in codes.iter().zip(&plan.looks).enumerate() {
        let mut tile = 0;
        if !blank[number]
            && let Some(place) = places.next()
        {
            upload.add(place, &encoded(&codes.map(|code| parts(code).0)));
            tile = place as u16;
        }
        let at = number / screen.columns * PLANE.0 + number % screen.columns;
        cells[at] = cell(tile, look.palette, is_dark(codes));
    }
    let mut list = Vec::new();
    for (number, (&piece, &room)) in plan.pieces.iter().zip(&rooms).enumerate() {
        upload.add(room, &piece_tiles(&tiles, &codes, piece));
        // The last one has the first behind it, which ends the list.
        let next = (number + 1) % plan.pieces.len();
        list.extend(sprite(tiles.corner(piece), room, next));
    }
    list.resize(MOST_SPRITES * SPRITE_BYTES, 0);
    upload.add(SPRITE_LIST, &list);
    let cells: Vec<u8> = cells.into_iter().flat_map(u16::to_be_bytes).collect();
    upload.add(BACK_PLANE, &cells);
    Ok(Converted {
        still: screen.still(Vec::new(), Vec::new()),
        palette: words(&plan),
        bytes: upload.bytes,
        loads: upload.loads,
    })
}

fn fixed(kept: &Kept) -> Fixed {
    let mut fixed = Fixed::default();
    for &(at, color) in &kept.colors {
        let (palette, entry) = (usize::from(at / 16), usize::from(at % 16));
        if entry > 0 {
            fixed[palette][entry - 1] = Some(native_levels(color));
        }
    }
    fixed
}

/// Takes the tiles for as many sprites as leave `wanted` others.
fn rooms_for_pieces(free: &mut Free, wanted: usize) -> Result<Vec<usize>, AssetError> {
    if wanted > free.len() {
        return Err(too_many(wanted - free.len()));
    }
    let size = PIECE.0 * PIECE.1;
    let mut rooms = Vec::new();
    while rooms.len() < MOST_SPRITES && free.len() >= wanted + size {
        let Some(room) = free.take_run(size) else {
            break;
        };
        rooms.push(room);
    }
    Ok(rooms)
}

/// The code of every pixel, as `shades.rs` has them.
fn mixed(screen: &Screen, plan: &Plan, blank: &[bool]) -> Vec<u8> {
    let choices: Vec<Vec<Choice>> = plan
        .looks
        .iter()
        .zip(blank)
        .map(|(look, blank)| match blank {
            true => Vec::new(),
            false => choices(&plan.palettes[look.palette], look.light),
        })
        .collect();
    diffuse(&screen.pixels, screen.width(), |x, y| {
        &choices[screen.tile_at(x, y)]
    })
}

fn encoded(pixels: &[u8; SIDE * SIDE]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(TILE_BYTES);
    push_tile(&mut bytes, pixels, Target::MegaDrive);
    bytes
}

/// Whether a tile is in shadow but where a sprite lights it up. Below a sprite, that is so
/// if no pixel is lit up beyond the usual: without the sprite, as in a fade, it is then too
/// dark in places, which is seen less than a tile that is too bright.
fn is_dark(codes: &[u8; SIDE * SIDE]) -> bool {
    let has = |shade| codes.iter().any(|&code| parts(code).1 == shade);
    has(SHADOW) && !has(HIGHLIGHT)
}

fn cell(tile: u16, palette: usize, is_dark: bool) -> u16 {
    let priority = if is_dark { 0 } else { PRIORITY };
    Target::MegaDrive.cell(tile, palette as u16) | priority
}

/// The tiles of a sprite, column by column.
fn piece_tiles(tiles: &Tiles, codes: &[[u8; SIDE * SIDE]], piece: usize) -> Vec<u8> {
    let (x, y) = tiles.corner(piece);
    let places = (0..PIECE.0).flat_map(|column| (0..PIECE.1).map(move |row| (column, row)));
    let tile = |(column, row)| codes.get((y + row) * tiles.columns + x + column);
    let light = |is_dark: bool, code: u8| match (is_dark, parts(code).1) {
        (true, SHADOW) | (false, NORMAL) => 0,
        (false, SHADOW) => DARKENS,
        _ => LIGHTENS,
    };
    let below = |tile: Option<&[u8; SIDE * SIDE]>| match tile {
        Some(codes) => codes.map(|code| light(is_dark(codes), code)),
        None => [0; SIDE * SIDE],
    };
    places
        .flat_map(|place| encoded(&below(tile(place))))
        .collect()
}

/// An entry of the sprite list: y, size and link, tile and attributes, x (Genesis Software
/// Manual, "Sprite Attribute Table").
fn sprite((column, row): (usize, usize), tile: usize, next: usize) -> [u8; SPRITE_BYTES] {
    let size = (PIECE.0 - 1) << 2 | (PIECE.1 - 1);
    let words = [
        (row * SIDE + ORIGIN) as u16,
        (size << 8 | next) as u16,
        Target::MegaDrive.cell(tile as u16, LAST_PALETTE) | PRIORITY,
        (column * SIDE + ORIGIN) as u16,
    ];
    std::array::from_fn(|at| words[at / 2].to_be_bytes()[at % 2])
}

/// The palettes, whose first colours are black.
fn words(plan: &Plan) -> Vec<u16> {
    let mut words = Vec::with_capacity(plan.palettes.len() * (PALETTE_COLORS + 1));
    for palette in &plan.palettes {
        words.push(0);
        words.extend(palette.map(native));
    }
    words
}
