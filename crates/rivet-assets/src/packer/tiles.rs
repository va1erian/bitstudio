//! The tiles of a tile sheet as they will be in video memory.

use std::collections::HashMap;

use rivet_mir::Target;

use super::TileSheet;
use crate::palette::Place;
use crate::sheet::{Indexed, PALETTE_COLORS};

/// The palette entries of an 8x8 tile.
pub(super) type Tile = [u8; 64];

const BLANK: Tile = [0; 64];

/// A sheet of more tiles than this is a painting and not a list of tiles: what
/// it repeats is in video memory once.
const MOST_COUNTED: usize = 256;

/// What shows one tile of a sheet.
#[derive(Clone, Copy)]
struct Shown {
    /// Its index in [`TilePlan::tiles`], or `None` for the blank tile.
    tile: Option<usize>,
    palette: usize,
    flips: u16,
}

/// The tiles a sheet puts in video memory, and how its cells use them.
pub(super) struct TilePlan {
    pub tiles: Vec<Tile>,
    shown: Vec<Shown>,
    consecutive: bool,
}

/// The palette entry of each colour number of `image`, for the colour numbers
/// in `colors` that `place` put in a palette.
pub(super) fn entries(image: &Indexed, colors: &[u8], place: &Place) -> Vec<u8> {
    let mut entries = vec![0; image.colors.len() + 1];
    for (&number, &entry) in colors.iter().zip(&place.entries) {
        entries[usize::from(number)] = entry;
    }
    entries
}

/// The 8x8 tile at tile position `x`, `y` of `pixels`, which are `width`
/// pixels wide.
pub(super) fn tile(pixels: &[u8], width: usize, x: usize, y: usize, map: &[u8]) -> Tile {
    std::array::from_fn(|i| {
        let at = (y * 8 + i / 8) * width + x * 8 + i % 8;
        map[usize::from(pixels[at])]
    })
}

impl TilePlan {
    /// `places` are those of the sheet's colour groups.
    pub fn new(sheet: &TileSheet, places: &[Place], target: Target) -> TilePlan {
        if !sheet.shown {
            return TilePlan {
                tiles: Vec::new(),
                shown: Vec::new(),
                consecutive: true,
            };
        }
        let image = &sheet.image;
        let groups = sheet.groups.colors.iter().zip(places);
        let maps: Vec<Vec<u8>> = groups.map(|(g, p)| entries(image, g, p)).collect();
        let columns = image.width / 8;
        let drawn = sheet.groups.of_tile.iter().enumerate().map(|(i, &group)| {
            let (x, y) = (i % columns, i / columns);
            let pixels = tile(&image.pixels, image.width, x, y, &maps[group]);
            (pixels, places[group].palette)
        });
        // A program may count from the first cell of a small sheet with one
        // palette.
        let counted = sheet.groups.of_tile.len() <= MOST_COUNTED;
        if counted && image.colors.len() <= PALETTE_COLORS {
            let palette = places[0].palette;
            let tiles: Vec<Tile> = drawn.map(|(pixels, _)| pixels).collect();
            let shown = (0..tiles.len()).map(|i| Shown {
                tile: Some(i),
                palette,
                flips: 0,
            });
            return TilePlan {
                shown: shown.collect(),
                tiles,
                consecutive: true,
            };
        }
        let mut tiles = Vec::new();
        let mut known = HashMap::new();
        let shown = drawn
            .map(|(pixels, palette)| {
                let (tile, flips) = find(&mut tiles, &mut known, pixels, target);
                Shown {
                    tile,
                    palette,
                    flips,
                }
            })
            .collect();
        TilePlan {
            tiles,
            shown,
            consecutive: false,
        }
    }

    /// The cells of the sheet when its first tile is number `first`, and the first palette
    /// is number `palettes`.
    pub fn set(&self, first: usize, palettes: u16, target: Target) -> super::TileSet {
        let cell = |shown: &Shown| {
            shown.tile.map_or(0, |tile| {
                let palette = palettes + shown.palette as u16;
                target.cell((first + tile) as u16, palette) | shown.flips
            })
        };
        super::TileSet {
            cells: self.shown.iter().map(cell).collect(),
            consecutive: self.consecutive,
        }
    }
}

/// The number of a tile and the bits that mirror it, adding it if neither it
/// nor its mirror images are known.
fn find(
    tiles: &mut Vec<Tile>,
    known: &mut HashMap<Tile, (usize, u16)>,
    pixels: Tile,
    target: Target,
) -> (Option<usize>, u16) {
    if pixels == BLANK {
        return (None, 0);
    }
    if let Some(&(tile, flips)) = known.get(&pixels) {
        return (Some(tile), flips);
    }
    let tile = tiles.len();
    let (flip_x, flip_y) = (target.cell_flip_x(), target.cell_flip_y());
    // The tile itself comes last, so that one that is its own mirror image is
    // shown as it is.
    for (mirror, flips) in [(63, flip_x | flip_y), (56, flip_y), (7, flip_x), (0, 0)] {
        let mirrored = std::array::from_fn(|i| pixels[i ^ mirror]);
        known.insert(mirrored, (tile, flips));
    }
    tiles.push(pixels);
    (Some(tile), 0)
}
