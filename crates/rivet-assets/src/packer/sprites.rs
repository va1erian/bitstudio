//! The tiles of sprites: those that are loaded, and the rooms of images whose frames
//! are sent when they are drawn.

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Piece, SpriteImage, Stream};
use rivet_mir::census::{Content, Sheet};

use super::SpriteSheet;
use super::area::Area;
use super::layout::widest_first;
use super::tiles::{Tile, entries, tile};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::palette::Place;
use crate::sprite::{Cut, cuts};
use crate::stage_set::Stages;

/// One sprite image cut up, with its repeated frames found.
pub(super) struct Plan<'a> {
    pub sheet: &'a SpriteSheet,
    cuts: Vec<Cut>,
    /// The pixels of each different frame.
    unique: Vec<Vec<u8>>,
    /// For each frame, which entry of `unique` it shows.
    frames: Vec<usize>,
    pub stages: Stages,
    /// How many different frames have room in video memory, if not all.
    rooms: Option<usize>,
}

impl<'a> Plan<'a> {
    pub fn new(sheet: &'a SpriteSheet, stages: Stages, target: Target) -> Self {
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
            rooms: sheet.rooms.filter(|&rooms| rooms < unique.len()),
            unique,
            frames,
            stages,
        }
    }

    /// The tiles of a frame.
    fn size(&self) -> usize {
        self.sheet.width / 8 * (self.sheet.height / 8)
    }

    /// How many frames there is room for.
    fn slots(&self) -> usize {
        self.rooms.unwrap_or(self.unique.len())
    }

    pub fn tile_count(&self) -> usize {
        self.slots() * self.size()
    }

    /// What people are told of it.
    pub fn census(&self) -> Sheet {
        Sheet {
            name: self.sheet.name.clone(),
            stages: self.stages.bits(),
            tiles: self.tile_count() as u32,
            content: Content::Frames {
                frames: self.unique.len() as u32,
                size: self.size() as u32,
                rooms: self.rooms.map(|rooms| rooms as u32),
            },
        }
    }

    /// Takes a room, and returns the first tile of each piece in it.
    fn room(&self, area: &mut Area, target: Target) -> Vec<usize> {
        if target == Target::Snes {
            let (width, height) = (self.sheet.width / 8, self.sheet.height / 8);
            let first = area.rectangle(width, height, self.stages);
            let at = |cut: &Cut| first + cut.x + cut.y * 16;
            return self.cuts.iter().map(at).collect();
        }
        let mut next = area.run(self.size(), self.stages);
        let at = |cut: &Cut| {
            let first = next;
            next += cut.w * cut.h;
            first
        };
        self.cuts.iter().map(at).collect()
    }

    /// Every tile that is loaded with its number, for pieces at `places`.
    pub fn tiles(
        &self,
        places: &[Vec<usize>],
        place: &Place,
        target: Target,
    ) -> Vec<(usize, Tile)> {
        if self.rooms.is_some() {
            return Vec::new();
        }
        let map = self.palette_entries(place);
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

    /// Appends all different frames, in the order that a room has their tiles.
    fn frame_tiles(&self, place: &Place, target: Target, out: &mut Vec<u8>) {
        let map = self.palette_entries(place);
        let (width, height) = (self.sheet.width / 8, self.sheet.height / 8);
        let order: Vec<(usize, usize)> = if target == Target::Snes {
            let rows = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
            rows.collect()
        } else {
            self.cuts
                .iter()
                .flat_map(|cut| cut.column_major())
                .collect()
        };
        for frame in &self.unique {
            for &(x, y) in &order {
                push_tile(out, &tile(frame, self.sheet.width, x, y, &map), target);
            }
        }
    }

    fn palette_entries(&self, place: &Place) -> Vec<u8> {
        let numbers: Vec<u8> = (1..=self.sheet.image.colors.len() as u8).collect();
        entries(&self.sheet.image, &numbers, place)
    }

    pub fn image(&self, places: &[Vec<usize>], palette: usize) -> SpriteImage {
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
        let shown: Vec<usize> = match self.rooms {
            Some(rooms) => (0..rooms).collect(),
            None => self.frames.clone(),
        };
        SpriteImage {
            width: self.sheet.width as u8,
            height: self.sheet.height as u8,
            palette: palette as u8,
            frames: shown.into_iter().map(pieces).collect(),
        }
    }
}

/// What of a sprite is placed in one go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A room for a whole frame.
    Room,
    /// A 16x16 piece on Super Nintendo.
    Block,
    /// Any other piece, whose tiles follow each other.
    Run,
}

/// The kinds that are placed one after the other. On Super Nintendo, runs are single
/// tiles, which fill what blocks and rooms left free.
///
/// A program without `stages` is given its video memory as a whole, so its rooms come
/// last: they begin empty, and shall take no space in the cartridge.
fn passes(target: Target, stages: bool) -> &'static [&'static [Kind]] {
    match (target, stages) {
        (Target::Snes, true) => &[&[Kind::Room], &[Kind::Block], &[Kind::Run]],
        (Target::Snes, false) => &[&[Kind::Block], &[Kind::Run], &[Kind::Room]],
        (_, true) => &[&[Kind::Room, Kind::Run]],
        (_, false) => &[&[Kind::Run], &[Kind::Room]],
    }
}

/// The first tile of every piece of every different frame of every sprite, or of
/// every room for one.
pub(super) fn place_sprites(
    plans: &[Plan],
    area: &mut Area,
    target: Target,
    stages: bool,
) -> Vec<Vec<Vec<usize>>> {
    let mut places: Vec<Vec<Vec<usize>>> = plans
        .iter()
        .map(|p| vec![vec![0; p.cuts.len()]; p.slots()])
        .collect();
    let order = widest_first(plans.iter().map(|p| p.stages));
    for pass in passes(target, stages) {
        for &i in &order {
            let plan = &plans[i];
            if plan.rooms.is_some() {
                if pass.contains(&Kind::Room) {
                    places[i].fill_with(|| plan.room(area, target));
                }
                continue;
            }
            for (cut, first) in places[i]
                .iter_mut()
                .flat_map(|pieces| plan.cuts.iter().zip(pieces))
            {
                let is_block = target == Target::Snes && cut.w == 2;
                let kind = if is_block { Kind::Block } else { Kind::Run };
                if pass.contains(&kind) {
                    *first = match kind {
                        Kind::Block => area.block(plan.stages),
                        _ => area.run(cut.w * cut.h, plan.stages),
                    };
                }
            }
        }
    }
    places
}

/// Puts the frames of all images with rooms in `assets`.
pub(super) fn stream(
    plans: &[Plan],
    places: &[Place],
    target: Target,
    assets: &mut Assets,
) -> Result<(), AssetError> {
    for (image, (plan, place)) in plans.iter().zip(places).enumerate() {
        if plan.rooms.is_none() {
            continue;
        }
        let first = assets.streamed.len() / TILE_BYTES;
        plan.frame_tiles(place, target, &mut assets.streamed);
        u16::try_from(assets.streamed.len() / TILE_BYTES).map_err(|_| {
            AssetError::new(
                "the frames that are sent when they are drawn take more than 65535 tiles",
            )
        })?;
        let at = |&unique: &usize| (first + unique * plan.size()) as u16;
        assets.streams.push(Stream {
            image: image as u8,
            name: plan.sheet.name.clone(),
            frames: plan.frames.iter().map(at).collect(),
            stages: plan.stages.bits(),
        });
    }
    Ok(())
}
