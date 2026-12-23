//! Numbering and encoding the tiles, within each target's video memory.

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Lettering, Piece, SpriteImage};

use super::{LetterSheet, Packed, Packer, SpriteSheet, TileSet};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::letters;
use crate::palette::{PALETTES, Packing};
use crate::sheet::Indexed;
use crate::sprite::{Cut, ObjArea, cuts};

/// Mega Drive tiles lie below the first tile map at VRAM `$C000`
/// (`docs/architecture.md`, memory maps).
const MD_TILES: usize = 0xC000 / TILE_BYTES;
/// Playfield cells of the PC and Super Nintendo have 10 bits for the tile.
const CELL_TILES: usize = 1 << 10;
/// All tiles of the PC.
const PC_TILES: usize = 2048;
/// Super Nintendo sprites address two pages of 256 tiles.
const SNES_SPRITE_TILES: usize = 512;

/// One sprite image cut up, with its repeated frames found.
struct Plan<'a> {
    sheet: &'a SpriteSheet,
    cuts: Vec<Cut>,
    /// The pixels of each different frame.
    unique: Vec<Vec<u8>>,
    /// For each frame, which entry of `unique` it shows.
    frames: Vec<usize>,
}

impl<'a> Plan<'a> {
    fn new(sheet: &'a SpriteSheet, target: Target) -> Self {
        let (w, h) = (sheet.width, sheet.height);
        let rows = sheet.image.pixels.len() / sheet.image.width / h;
        let mut unique: Vec<Vec<u8>> = Vec::new();
        let frames = (0..rows)
            .flat_map(|y| (0..sheet.image.width / w).map(move |x| (x, y)))
            .map(|(x, y)| {
                let pixels = sheet.image.region(x * w, y * h, w, h);
                unique.iter().position(|u| *u == pixels).unwrap_or_else(|| {
                    unique.push(pixels);
                    unique.len() - 1
                })
            })
            .collect();
        Plan {
            sheet,
            cuts: cuts(target, w / 8, h / 8),
            unique,
            frames,
        }
    }

    fn tile_count(&self) -> usize {
        self.unique.len() * self.sheet.width / 8 * self.sheet.height / 8
    }
}

/// The colour numbers of one sheet rewritten to its palette's entries.
fn entries(image: &Indexed, palette: &[u16]) -> [u8; 16] {
    let mut entries = [0; 16];
    for (entry, color) in entries[1..].iter_mut().zip(&image.colors) {
        let position = palette.iter().position(|c| c == color);
        // The packing put every colour of the sheet in this palette.
        *entry = position.map_or(0, |p| p as u8 + 1);
    }
    entries
}

/// The palette entries of the 8x8 tile at tile position `x`, `y` of `pixels`,
/// which are `width` pixels wide.
fn tile(pixels: &[u8], width: usize, x: usize, y: usize, map: &[u8; 16]) -> [u8; 64] {
    std::array::from_fn(|i| {
        let at = (y * 8 + i / 8) * width + x * 8 + i % 8;
        map[usize::from(pixels[at])]
    })
}

pub(super) fn lay_out(packer: &Packer, packing: &Packing) -> Result<Packed, AssetError> {
    let target = packer.target;
    let plans: Vec<Plan> = packer
        .sprite_sheets
        .iter()
        .map(|sheet| Plan::new(sheet, target))
        .collect();
    check_budgets(packer, &plans)?;

    let mut assets = Assets {
        palette: palette_words(packing),
        tiles: vec![0; TILE_BYTES], // The blank tile 0.
        ..Assets::default()
    };
    let (tile_palettes, sprite_palettes) = packing.palette_of.split_at(packer.tile_sheets.len());
    let tile_sets = packer
        .tile_sheets
        .iter()
        .zip(tile_palettes)
        .map(|(sheet, &palette)| {
            let map = entries(&sheet.image, &packing.colors[palette]);
            add_tile_sheet(&mut assets.tiles, &sheet.image, &map, palette, target)
        })
        .collect();
    let mut letter_cell = 0;
    if let Some(letters) = &packer.letters {
        let palette = tile_palettes[letters.font.0];
        let map = entries(
            &packer.tile_sheets[letters.font.0].image,
            &packing.colors[palette],
        );
        assets.lettering = lettering(packer, letters, &map, assets.tiles.len() / TILE_BYTES);
        letter_cell = target.cell(assets.lettering.first, palette as u16);
        let blank = usize::from(letters.tiles) * TILE_BYTES;
        assets.tiles.resize(assets.tiles.len() + blank, 0);
    }

    let places = place_sprites(target, &plans, assets.tiles.len() / TILE_BYTES);
    if let Some(len) = places.obj_len {
        check_snes_sprites(&plans, len)?;
        assets.sprite_tiles = vec![0; len * TILE_BYTES];
    }
    for ((plan, places), &palette) in plans.iter().zip(places.sprites).zip(sprite_palettes) {
        let map = entries(&plan.sheet.image, &packing.colors[palette]);
        add_sprite_tiles(&mut assets, plan, &places, &map, target);
        assets.sprites.push(image_of(plan, &places, palette));
    }
    Ok(Packed {
        assets,
        tile_sets,
        letter_cell,
    })
}

/// The pictures of the letters, to be drawn into tiles from `first` on.
fn lettering(packer: &Packer, letters: &LetterSheet, map: &[u8; 16], first: usize) -> Lettering {
    let image = &packer.tile_sheets[letters.font.0].image;
    let columns = image.width / 8;
    let paper = map[usize::from(image.pixels[0])];
    let mut pictures = Vec::new();
    for (i, &extent) in letters.extents.iter().enumerate() {
        let pixels = tile(&image.pixels, image.width, i % columns, i / columns, map);
        let pixels = letters::picture(&pixels, extent, paper);
        push_tile(&mut pictures, &pixels, packer.target);
    }
    Lettering {
        pictures,
        first: first as u16,
        tiles: letters.tiles,
    }
}

/// Appends a tile sheet's tiles and returns the cells that show them.
fn add_tile_sheet(
    tiles: &mut Vec<u8>,
    image: &Indexed,
    map: &[u8; 16],
    palette: usize,
    target: Target,
) -> TileSet {
    let base = tiles.len() / TILE_BYTES;
    let columns = image.width / 8;
    let count = image.pixels.len() / 64;
    for i in 0..count {
        let pixels = tile(&image.pixels, image.width, i % columns, i / columns, map);
        push_tile(tiles, &pixels, target);
    }
    let cells = (base..base + count)
        .map(|n| target.cell(n as u16, palette as u16))
        .collect();
    TileSet { cells }
}

/// Writes the tiles of one sprite image where `places` put its pieces.
fn add_sprite_tiles(
    assets: &mut Assets,
    plan: &Plan,
    places: &[Vec<usize>],
    map: &[u8; 16],
    target: Target,
) {
    for (frame, pieces) in plan.unique.iter().zip(places) {
        for (cut, &first) in plan.cuts.iter().zip(pieces) {
            for (n, (x, y)) in cut.column_major().enumerate() {
                let pixels = tile(frame, plan.sheet.width, x, y, map);
                if target == Target::Snes {
                    // Rows of a piece are a row of the tile area apart.
                    let at = first + (x - cut.x) + (y - cut.y) * 16;
                    write_tile(&mut assets.sprite_tiles, at, &pixels, target);
                } else {
                    debug_assert_eq!(first + n, assets.tiles.len() / TILE_BYTES);
                    push_tile(&mut assets.tiles, &pixels, target);
                }
            }
        }
    }
}

/// The first tile of every piece of every different frame of every sprite.
struct Places {
    sprites: Vec<Vec<Vec<usize>>>,
    /// The size of the Super Nintendo sprite tile area in tiles.
    obj_len: Option<usize>,
}

fn place_sprites(target: Target, plans: &[Plan], mut next: usize) -> Places {
    let mut sprites: Vec<Vec<Vec<usize>>> = plans
        .iter()
        .map(|p| vec![vec![0; p.cuts.len()]; p.unique.len()])
        .collect();
    if target != Target::Snes {
        for (plan, frames) in plans.iter().zip(&mut sprites) {
            for pieces in frames {
                for (cut, first) in plan.cuts.iter().zip(pieces) {
                    *first = next;
                    next += cut.w * cut.h;
                }
            }
        }
        return Places {
            sprites,
            obj_len: None,
        };
    }
    let mut area = ObjArea::default();
    // All 16x16 pieces of all sprites first, then the single tiles.
    for size in [2, 1] {
        for (plan, frames) in plans.iter().zip(&mut sprites) {
            for pieces in frames {
                for (cut, first) in plan.cuts.iter().zip(pieces) {
                    if cut.w == size {
                        *first = if size == 2 {
                            area.block()
                        } else {
                            area.single()
                        };
                    }
                }
            }
        }
    }
    Places {
        sprites,
        obj_len: Some(area.len()),
    }
}

fn write_tile(area: &mut [u8], at: usize, pixels: &[u8; 64], target: Target) {
    let mut bytes = Vec::with_capacity(TILE_BYTES);
    push_tile(&mut bytes, pixels, target);
    area[at * TILE_BYTES..][..TILE_BYTES].copy_from_slice(&bytes);
}

fn image_of(plan: &Plan, places: &[Vec<usize>], palette: usize) -> SpriteImage {
    let pieces = |unique: usize| {
        plan.cuts
            .iter()
            .zip(&places[unique])
            .map(|(cut, &first)| Piece {
                dx: (cut.x * 8) as u8,
                dy: (cut.y * 8) as u8,
                w: cut.w as u8,
                h: cut.h as u8,
                tile: first as u16,
            })
            .collect()
    };
    SpriteImage {
        width: plan.sheet.width as u8,
        height: plan.sheet.height as u8,
        palette: palette as u8,
        frames: plan.frames.iter().map(|&u| pieces(u)).collect(),
    }
}

fn palette_words(packing: &Packing) -> Vec<u16> {
    let mut words = vec![0; PALETTES * 16]; // Unused entries are black.
    for (palette, colors) in words.chunks_mut(16).zip(&packing.colors) {
        palette[1..1 + colors.len()].copy_from_slice(colors);
    }
    words
}

/// Checks everything but the Super Nintendo sprite area, whose size is known
/// only once its tiles are placed.
fn check_budgets(packer: &Packer, plans: &[Plan]) -> Result<(), AssetError> {
    let playfield: Vec<(&str, usize)> = packer
        .tile_sheets
        .iter()
        .map(|s| (s.name.as_str(), s.image.pixels.len() / 64))
        .chain(
            packer
                .letters
                .iter()
                .map(|l| ("letters", usize::from(l.tiles))),
        )
        .collect();
    let sprites = plans
        .iter()
        .map(|p| (p.sheet.name.as_str(), p.tile_count()));
    let everything: Vec<(&str, usize)> = playfield.iter().copied().chain(sprites).collect();
    // The blank tile counts too.
    let total = |sheets: &[(&str, usize)]| 1 + sheets.iter().map(|s| s.1).sum::<usize>();
    let check = |sheets: &[(&str, usize)], limit: usize, what: &str| {
        over_budget(sheets, total(sheets), limit, what)
    };
    match packer.target {
        Target::MegaDrive => check(&everything, MD_TILES, "Mega Drive video memory"),
        Target::Pc => {
            check(&playfield, CELL_TILES, "the PC's playfields")?;
            check(&everything, PC_TILES, "the PC's tile memory")
        }
        Target::Snes => check(&playfield, CELL_TILES, "the Super Nintendo's playfields"),
    }
}

fn check_snes_sprites(plans: &[Plan], len: usize) -> Result<(), AssetError> {
    let sheets: Vec<(&str, usize)> = plans
        .iter()
        .map(|p| (p.sheet.name.as_str(), p.tile_count()))
        .collect();
    over_budget(
        &sheets,
        len,
        SNES_SPRITE_TILES,
        "the Super Nintendo's sprite memory",
    )
}

/// Fails if `used` tiles exceed `limit`, naming the largest of `sheets`.
fn over_budget(
    sheets: &[(&str, usize)],
    used: usize,
    limit: usize,
    what: &str,
) -> Result<(), AssetError> {
    if used <= limit {
        return Ok(());
    }
    let mut largest = sheets.to_vec();
    largest.sort_by_key(|&(_, tiles)| std::cmp::Reverse(tiles));
    let list: Vec<String> = largest
        .iter()
        .take(3)
        .map(|(name, tiles)| format!("`{name}` ({tiles} tiles)"))
        .collect();
    Err(AssetError::new(format!(
        "{} tiles too many for {what}, which holds {limit}; the largest sheets are {}",
        used - limit,
        list.join(", ")
    )))
}
