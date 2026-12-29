//! A picture on a Super Nintendo: BG1 in mode 3, whose tiles have 8 bits a pixel, and so
//! any of 256 colours (fullsnes, "SNES PPU Video Modes"; jgenesis
//! snes-core/src/ppu/registers.rs, `BgMode::bg1_bpp`). In mode 7 there are as many, but only
//! 256 different tiles, less than a third of a screen.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::assets::{SNES_STILL_MAP, Still};

use super::colors::{Choice, few_for_many};
use super::dither::diffuse;
use super::memory::{Free, Upload, too_many};
use super::{Converted, Kept, SIDE, Screen, is_black};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};

/// The colours of the machine. The first is black, and also what is behind the picture.
const COLORS: usize = 256;
/// Tiles of 32 bytes in one of 64.
const HALVES: usize = 2;
/// Video memory in tiles of 32 bytes.
const MEMORY: usize = 0x1_0000 / TILE_BYTES;
/// The cells of the picture's map, in a row and in a column.
const MAP_SIDE: usize = 32;

/// The tiles of 32 bytes in these words of video memory.
const fn tiles(words: std::ops::Range<usize>) -> std::ops::Range<usize> {
    words.start * 2 / TILE_BYTES..words.end * 2 / TILE_BYTES
}

/// The picture's map.
const MAP: std::ops::Range<usize> =
    tiles(SNES_STILL_MAP as usize..SNES_STILL_MAP as usize + MAP_SIDE * MAP_SIDE);
/// The map of the front layer, for text below the picture, and what the layer of letters
/// has: tiles and a map (`docs/architecture.md`, "Memory maps").
const FRONT_MAP: std::ops::Range<usize> = tiles(0x4000..0x4800);
const LETTER_LAYER: std::ops::Range<usize> = tiles(0x5000..0x6000);

pub(super) fn convert(screen: &Screen, kept: &Kept) -> Result<Converted, AssetError> {
    let blank: Vec<bool> = screen
        .tiles_of(&screen.pixels)
        .iter()
        .map(is_black)
        .collect();
    let palette = palette(screen, kept);
    let choices: Vec<Choice> = (0..=u8::MAX)
        .zip(&palette)
        .map(|(code, &color)| Choice {
            color: Target::Snes.shown(color).map(i32::from),
            code,
        })
        .collect();
    let codes = diffuse(&screen.pixels, screen.width(), |x, y| {
        if blank[screen.tile_at(x, y)] {
            &[]
        } else {
            &choices
        }
    });

    let free = free(screen, kept);
    let mut free = free.pairs();
    let mut upload = Upload::default();
    let mut places = HashMap::new();
    let mut map = vec![0; MAP_SIDE * MAP_SIDE];
    let mut missing = 0;
    for (cell, codes) in map.iter_mut().zip(screen.tiles_of(&codes)) {
        let place = *places.entry(codes).or_insert_with(|| {
            let place = free.next();
            match place {
                Some(place) => upload.add(place, &encoded(&codes)),
                None => missing += HALVES,
            }
            place.unwrap_or(0)
        });
        *cell = (place / HALVES) as u16;
    }
    if missing > 0 {
        return Err(too_many(missing));
    }
    let map: Vec<u8> = map.into_iter().flat_map(u16::to_le_bytes).collect();
    upload.add(MAP.start, &map);
    Ok(Converted {
        still: screen.still(palette, Vec::new()),
        palette: Vec::new(),
        bytes: upload.bytes,
        loads: upload.loads,
    })
}

/// The colours: black, those that are kept, and in all other places the picture's own.
fn palette(screen: &Screen, kept: &Kept) -> Vec<u16> {
    let mut fixed = [None; COLORS];
    fixed[0] = Some(0);
    for &(at, color) in &kept.colors {
        fixed[usize::from(at)] = Some(color);
    }
    let free = fixed.iter().filter(|color| color.is_none()).count();
    let found = few_for_many(screen.pixels.iter().copied(), free);
    let mut found = found
        .into_iter()
        .map(|color| Target::Snes.color(color.map(|part| part as u8)));
    fixed
        .map(|color| color.or_else(|| found.next()).unwrap_or(0))
        .to_vec()
}

fn free(screen: &Screen, kept: &Kept) -> Free {
    // The first two are the blank tile and one that shares its 64 bytes.
    let mut all_kept = vec![0..HALVES, MAP];
    all_kept.extend(kept.tiles.iter().cloned());
    if screen.rows < usize::from(Still::ALL_ROWS) {
        all_kept.push(FRONT_MAP);
        if kept.letter_layer {
            all_kept.push(LETTER_LAYER);
        }
    }
    Free::new(std::iter::once(0..MEMORY), &all_kept)
}

/// A tile of 64 bytes: the lower four bits of each pixel as a tile of 32, then the others.
fn encoded(codes: &[u8; SIDE * SIDE]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(HALVES * TILE_BYTES);
    push_tile(&mut bytes, &codes.map(|code| code & 15), Target::Snes);
    push_tile(&mut bytes, &codes.map(|code| code >> 4), Target::Snes);
    bytes
}
