//! Numbering and encoding the tiles, within each target's video memory.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Load, Piece, SpriteImage, Stage};

use super::area::Area;
use super::budget::{Budget, Size};
use super::canvas;
use super::lettering::{self, Room};
use super::tiles::{Tile, TilePlan, entries, tile};
use super::{Packed, Packer, SpriteSheet, TileSet};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::palette::{PALETTES, Packing, Place};
use crate::sprite::{Cut, cuts};
use crate::stage_set::Stages;

/// Mega Drive tiles lie below the first tile map at VRAM `$C000`
/// (`docs/architecture.md`, memory maps).
const MD_TILES: usize = 0xC000 / TILE_BYTES;
/// Playfield cells of the PC and Super Nintendo have 10 bits for the tile.
const CELL_TILES: usize = 1 << 10;
/// All tiles of the PC.
const PC_TILES: usize = 2048;
/// Super Nintendo sprites address two pages of 256 tiles.
const SNES_SPRITE_TILES: usize = 512;

/// How many tiles playfield cells can show.
fn cell_tiles(target: Target) -> usize {
    match target {
        Target::MegaDrive => MD_TILES,
        _ => CELL_TILES,
    }
}

/// One sprite image cut up, with its repeated frames found.
struct Plan<'a> {
    sheet: &'a SpriteSheet,
    cuts: Vec<Cut>,
    /// The pixels of each different frame.
    unique: Vec<Vec<u8>>,
    /// For each frame, which entry of `unique` it shows.
    frames: Vec<usize>,
    stages: Stages,
}

impl<'a> Plan<'a> {
    fn new(sheet: &'a SpriteSheet, stages: Stages, target: Target) -> Self {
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
            stages,
        }
    }

    fn tile_count(&self) -> usize {
        self.unique.len() * self.sheet.width / 8 * self.sheet.height / 8
    }

    /// Every tile with its number, for pieces at `places`.
    fn tiles(&self, places: &[Vec<usize>], place: &Place, target: Target) -> Vec<(usize, Tile)> {
        let numbers: Vec<u8> = (1..=self.sheet.image.colors.len() as u8).collect();
        let map = entries(&self.sheet.image, &numbers, place);
        let mut tiles = Vec::new();
        for (frame, pieces) in self.unique.iter().zip(places) {
            for (cut, &first) in self.cuts.iter().zip(pieces) {
                for (n, (x, y)) in cut.column_major().enumerate() {
                    let at = if target == Target::Snes {
                        // Rows of a piece are a row of the tile area apart.
                        first + (x - cut.x) + (y - cut.y) * 16
                    } else {
                        first + n
                    };
                    tiles.push((at, tile(frame, self.sheet.width, x, y, &map)));
                }
            }
        }
        tiles.sort_by_key(|(at, _)| *at);
        tiles
    }

    fn image(&self, places: &[Vec<usize>], palette: usize) -> SpriteImage {
        let pieces = |unique: usize| {
            let placed = self.cuts.iter().zip(&places[unique]);
            placed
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
            width: self.sheet.width as u8,
            height: self.sheet.height as u8,
            palette: palette as u8,
            frames: self.frames.iter().map(|&u| pieces(u)).collect(),
        }
    }
}

/// The tiles of one sheet with their numbers in video memory, rising.
pub(super) struct Part {
    pub stages: Stages,
    pub tiles: Vec<(usize, Tile)>,
}

pub(super) fn lay_out(packer: &Packer, packing: &Packing) -> Result<Packed, AssetError> {
    let target = packer.target;
    let mut area = Area::with_blank();

    let mut places = packing.places.as_slice();
    let mut tile_plans = Vec::new();
    let mut tile_places = Vec::new();
    for (i, sheet) in packer.tile_sheets.iter().enumerate() {
        let (own, rest) = places.split_at(sheet.groups.colors.len());
        places = rest;
        tile_places.push(own);
        let plan = TilePlan::new(sheet, own, target);
        tile_plans.push((plan, packer.stages_of_tiles(i)));
    }
    let mut sizes: Vec<Size> = Vec::new();
    for (sheet, (plan, stages)) in packer.tile_sheets.iter().zip(&tile_plans) {
        sizes.push((&sheet.name, *stages, plan.tiles.len()));
    }
    let mut firsts = vec![0; tile_plans.len()];
    for i in widest_first(tile_plans.iter().map(|p| p.1)) {
        firsts[i] = area.run(tile_plans[i].0.tiles.len(), tile_plans[i].1);
    }
    let canvas_place = packer.canvas.as_ref().and(places.last());
    let canvas = canvas::reserve(packer, canvas_place, &mut area, &mut sizes);
    let mut letter_room = Room::new(packer, cell_tiles(target), &mut area, &mut sizes);
    let budget = Budget { packer };
    match target {
        Target::Pc => {
            budget.check(&area, &sizes, CELL_TILES, "the PC's playfields")?;
            // The sprites, whose tiles have higher numbers, leave them alone.
            letter_room.measure(packer, &area)?;
            letter_room.reserve(&mut area);
        }
        Target::Snes => {
            budget.check(&area, &sizes, CELL_TILES, "the Super Nintendo's playfields")?;
            letter_room.measure(packer, &area)?;
        }
        // Playfield and sprite tiles have one budget, which is checked below. Machines
        // of 3D projects have no playfields.
        _ => {}
    }

    let plans: Vec<Plan> = packer
        .sprite_sheets
        .iter()
        .enumerate()
        .map(|(i, sheet)| Plan::new(sheet, packer.stages_of_sprite(i), target))
        .collect();
    let sprite_sizes = plans
        .iter()
        .map(|p| (p.sheet.name.as_str(), p.stages, p.tile_count()));
    let mut objects = Area::default();
    let sprite_places = if target == Target::Snes {
        let sizes: Vec<Size> = sprite_sizes.collect();
        let places = place_sprites(&plans, &mut objects, target);
        budget.check(
            &objects,
            &sizes,
            SNES_SPRITE_TILES,
            "the Super Nintendo's sprite memory",
        )?;
        places
    } else {
        sizes.extend(sprite_sizes);
        let places = place_sprites(&plans, &mut area, target);
        let (limit, what) = match target {
            Target::Pc => (PC_TILES, "the PC's tile memory"),
            _ => (MD_TILES, "Mega Drive video memory"),
        };
        budget.check(&area, &sizes, limit, what)?;
        if target == Target::MegaDrive {
            letter_room.measure(packer, &area)?;
        }
        places
    };

    let blank = Part {
        stages: Stages::NONE,
        tiles: vec![(0, [0; 64])],
    };
    let mut parts = vec![blank];
    parts.extend(letter_room.part(packer));
    parts.extend(canvas::part(packer, canvas));
    parts.extend(
        tile_plans
            .iter()
            .zip(&firsts)
            .map(|((plan, stages), &first)| Part {
                stages: *stages,
                tiles: (first..).zip(plan.tiles.iter().copied()).collect(),
            }),
    );
    let sprite_parts = plans
        .iter()
        .zip(&sprite_places)
        .zip(places)
        .map(|((plan, at), place)| Part {
            stages: plan.stages,
            tiles: plan.tiles(at, place, target),
        });
    let mut object_parts = Vec::new();
    if target == Target::Snes {
        object_parts.extend(sprite_parts);
    } else {
        parts.extend(sprite_parts);
    }

    let tile_sets: Vec<TileSet> = tile_plans
        .iter()
        .zip(&firsts)
        .map(|((plan, _), &first)| plan.set(first, target))
        .collect();
    let mut assets = Assets {
        palette: palette_words(packing, 0),
        sprites: plans
            .iter()
            .zip(&sprite_places)
            .zip(places)
            .map(|((plan, at), place)| plan.image(at, place.palette))
            .collect(),
        canvas,
        ..Assets::default()
    };
    if packer.stages.is_empty() {
        assets.tiles = memory(&parts, target);
        assets.sprite_tiles = memory(&object_parts, target);
    } else {
        store(packer, packing, &mut assets, &parts, &object_parts)?;
    }
    let mut letter_cell = 0;
    if let Some(letters) = &packer.letters {
        let place = &tile_places[letters.font.0][0];
        assets.lettering = lettering::pictures(packer, letters, place, &letter_room);
        letter_cell = target.cell(assets.lettering.first, place.palette as u16);
    }
    Ok(Packed {
        assets,
        tile_sets,
        letter_cell,
        letters_taken: letter_room.taken,
        inks: canvas::inks(packer, canvas_place),
    })
}

/// The order in which sheets take their tiles: those in most stages first, so
/// that they leave one gap for the others and not many.
fn widest_first(stages: impl Iterator<Item = Stages>) -> Vec<usize> {
    let mut order: Vec<(usize, Stages)> = stages.enumerate().collect();
    order.sort_by_key(|(_, stages)| std::cmp::Reverse(stages.count()));
    order.into_iter().map(|(i, _)| i).collect()
}

/// The first tile of every piece of every different frame of every sprite.
fn place_sprites(plans: &[Plan], area: &mut Area, target: Target) -> Vec<Vec<Vec<usize>>> {
    let mut places: Vec<Vec<Vec<usize>>> = plans
        .iter()
        .map(|p| vec![vec![0; p.cuts.len()]; p.unique.len()])
        .collect();
    let order = widest_first(plans.iter().map(|p| p.stages));
    // Super Nintendo: all 16x16 pieces of all sprites first, then the single
    // tiles, which fill what the blocks left free.
    let passes: &[bool] = if target == Target::Snes {
        &[true, false]
    } else {
        &[false]
    };
    for blocks in passes {
        for &i in &order {
            let plan = &plans[i];
            for (cut, first) in places[i]
                .iter_mut()
                .flat_map(|pieces| plan.cuts.iter().zip(pieces))
            {
                let is_block = target == Target::Snes && cut.w == 2;
                if is_block != *blocks {
                    continue;
                }
                *first = if is_block {
                    area.block(plan.stages)
                } else {
                    area.run(cut.w * cut.h, plan.stages)
                };
            }
        }
    }
    places
}

/// The video memory that holds all parts.
fn memory(parts: &[Part], target: Target) -> Vec<u8> {
    let tiles = parts.iter().flat_map(|p| &p.tiles);
    let end = tiles.clone().map(|(at, _)| at + 1).max().unwrap_or(0);
    let mut memory = vec![0; end * TILE_BYTES];
    for (at, pixels) in tiles {
        let mut bytes = Vec::with_capacity(TILE_BYTES);
        push_tile(&mut bytes, pixels, target);
        memory[at * TILE_BYTES..][..TILE_BYTES].copy_from_slice(&bytes);
    }
    memory
}

/// Stores the tiles of all parts one after the other, and for each stage what
/// it loads of them.
fn store(
    packer: &Packer,
    packing: &Packing,
    assets: &mut Assets,
    tiles: &[Part],
    sprite_tiles: &[Part],
) -> Result<(), AssetError> {
    let count = packer.stages.len();
    let (bytes, loads) = pool(tiles, count, packer.target)?;
    let (sprite_bytes, sprite_loads) = pool(sprite_tiles, count, packer.target)?;
    assets.tiles = bytes;
    assets.sprite_tiles = sprite_bytes;
    assets.stages = loads
        .into_iter()
        .zip(sprite_loads)
        .enumerate()
        .map(|(stage, (tiles, sprite_tiles))| Stage {
            palette: palette_words(packing, stage),
            tiles,
            sprite_tiles,
        })
        .collect();
    Ok(())
}

/// Tiles as they are stored, and what each stage loads of them.
type Pool = (Vec<u8>, Vec<Vec<Load>>);

/// A part that has the same tiles as an earlier one, as a recoloured copy of
/// a sheet does, is not stored again. Its tiles may be in another order: the
/// numbers they have in video memory depend on the sheet's neighbours.
fn pool(parts: &[Part], stages: usize, target: Target) -> Result<Pool, AssetError> {
    let mut bytes = Vec::new();
    let mut loads: Vec<Vec<Load>> = vec![Vec::new(); stages];
    // The first tile and the tiles of each stored part, by its tiles in any order.
    let mut stored: HashMap<Vec<Tile>, (usize, Vec<Tile>)> = HashMap::new();
    for part in parts {
        let tiles: Vec<Tile> = part.tiles.iter().map(|&(_, pixels)| pixels).collect();
        let mut key = tiles.clone();
        key.sort_unstable();
        let known = stored.get(&key);
        let next = bytes.len() / TILE_BYTES;
        for (i, (to, pixels)) in part.tiles.iter().enumerate() {
            let at = match known {
                // At the same place in the part if it can, so that one load
                // takes many tiles.
                Some((first, there)) if there[i] == *pixels => first + i,
                Some((first, there)) => {
                    first + there.iter().position(|t| t == pixels).unwrap_or_default()
                }
                None => {
                    push_tile(&mut bytes, pixels, target);
                    next + i
                }
            };
            let from = u16::try_from(at).map_err(|_| {
                AssetError::new("the graphics of all stages take more than 65536 tiles")
            })?;
            let to = *to as u16;
            for (stage, loads) in loads.iter_mut().enumerate() {
                if !part.stages.contains(stage) {
                    continue;
                }
                match loads.last_mut() {
                    Some(last) if last.from + last.count == from && last.to + last.count == to => {
                        last.count += 1;
                    }
                    _ => loads.push(Load { from, to, count: 1 }),
                }
            }
        }
        if known.is_none() {
            stored.insert(key, (next, tiles));
        }
    }
    Ok((bytes, loads))
}

fn palette_words(packing: &Packing, stage: usize) -> Vec<u16> {
    let mut words = vec![0; PALETTES * 16]; // Unused entries are black.
    for (palette, colors) in words.chunks_mut(16).zip(&packing.stages[stage]) {
        for (word, color) in palette[1..].iter_mut().zip(colors) {
            *word = color.unwrap_or(0);
        }
    }
    words
}
