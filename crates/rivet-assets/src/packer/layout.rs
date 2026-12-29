//! Numbering and encoding the tiles, within each target's video memory.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Load, PC_TILES, Stage};
use rivet_mir::census::{Census, Content, Sheet};

use super::area::Area;
use super::budget::{Budget, Size};
use super::canvas;
use super::lettering::{self, Room};
use super::sprites::{Plan, place_sprites, stream};
use super::stills;
use super::tiles::{Tile, TilePlan};
use super::{Packed, Packer, TileSet};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::palette::Packing;
use crate::stage_set::Stages;

/// Mega Drive tiles lie below the first tile map at VRAM `$C000`
/// (`docs/architecture.md`, memory maps).
const MD_TILES: usize = 0xC000 / TILE_BYTES;
/// Playfield cells of the PC and Super Nintendo have 10 bits for the tile.
const CELL_TILES: usize = 1 << 10;
/// Super Nintendo sprites address two pages of 256 tiles.
const SNES_SPRITE_TILES: usize = 512;

/// How many tiles playfield cells can show.
fn cell_tiles(target: Target) -> usize {
    match target {
        Target::MegaDrive => MD_TILES,
        _ => CELL_TILES,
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
        let places = place_sprites(&plans, &mut objects, target, !packer.stages.is_empty());
        budget.check(
            &objects,
            &sizes,
            SNES_SPRITE_TILES,
            "the Super Nintendo's sprite memory",
        )?;
        places
    } else {
        sizes.extend(sprite_sizes);
        let places = place_sprites(&plans, &mut area, target, !packer.stages.is_empty());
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
        .map(|((plan, _), &first)| plan.set(first, packer.first_palette(), target))
        .collect();
    let mut assets = Assets {
        palette: palette_words(packing, 0, target),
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
    stream(&plans, places, target, &mut assets)?;
    if target.is_console() {
        assets.census = census(packer, &tile_plans, &plans);
    }
    let mut letter_cell = 0;
    if let Some(letters) = &packer.letters {
        let place = &tile_places[letters.font.0][0];
        assets.lettering = lettering::pictures(packer, letters, place, &letter_room);
        let palette = if packer.has_letter_layer() {
            0
        } else {
            place.palette as u16
        };
        letter_cell = target.cell(assets.lettering.first, palette);
    }
    stills::add(packer, packing, &area, &mut letter_room, &mut assets)?;
    Ok(Packed {
        assets,
        tile_sets,
        letter_cell,
        letters_taken: letter_room.taken,
        inks: canvas::inks(packer, canvas_place),
    })
}

/// All sheets with what they take. Which tiles maps use is known to the compiler alone.
fn census(packer: &Packer, tiles: &[(TilePlan, Stages)], sprites: &[Plan]) -> Census {
    let sheets = packer.tile_sheets.iter().zip(tiles);
    let sheets = sheets.map(|(sheet, (plan, stages))| Sheet {
        name: sheet.name.clone(),
        stages: stages.bits(),
        tiles: plan.tiles.len() as u32,
        content: Content::Tiles { on_screen: None },
    });
    Census {
        stages: packer.stages.iter().map(|s| s.name.clone()).collect(),
        sheets: sheets.chain(sprites.iter().map(Plan::census)).collect(),
    }
}

/// The order in which sheets take their tiles: those in most stages first, so
/// that they leave one gap for the others and not many.
pub(super) fn widest_first(stages: impl Iterator<Item = Stages>) -> Vec<usize> {
    let mut order: Vec<(usize, Stages)> = stages.enumerate().collect();
    order.sort_by_key(|(_, stages)| std::cmp::Reverse(stages.count()));
    order.into_iter().map(|(i, _)| i).collect()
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
            palette: palette_words(packing, stage, packer.target),
            tiles,
            sprite_tiles,
            still: None,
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
            let from = u16::try_from(at).map_err(|_| too_many_tiles())?;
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

pub(super) fn too_many_tiles() -> AssetError {
    AssetError::new("the graphics of all stages take more than 65536 tiles")
}

fn palette_words(packing: &Packing, stage: usize, target: Target) -> Vec<u16> {
    let mut words = vec![0; target.colors()]; // Unused entries are black.
    for (palette, colors) in words.chunks_mut(16).zip(&packing.stages[stage]) {
        for (word, color) in palette[1..].iter_mut().zip(colors) {
            *word = color.unwrap_or(0);
        }
    }
    words
}
