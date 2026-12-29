//! The checks that let the machine run a program without distrusting it.

use rivet_mir::assets::{Assets, LETTERS, Lettering, MAX_LINES, PC_TILES, SpriteImage, Stage};
use rivet_mir::space::Space;
use rivet_mir::{Kind, Target};

use super::{Image, ImageError, MAX_CODE, MAX_SLOTS, space};
use crate::op::{Limits, Op};

/// The most tiles sprite pieces can index.
const MAX_TILES: usize = 1 << 16;
/// The tiles of the PC's video memory. Sprite pieces of a program without
/// stages may lie beyond: all its tiles are then video memory.
pub(crate) const VIDEO_TILES: usize = PC_TILES;
/// The tiles a playfield cell can show.
const CELL_TILES: usize = 1024;
/// The bytes of one tile.
pub(crate) const TILE_BYTES: usize = 32;
/// The most sprite images: `HalOp::Sprite` numbers them with a `U8`.
const MAX_SPRITES: usize = 256;
/// The most pieces a frame can have: 64x64 pixels of 8x8 pieces.
const MAX_PIECES: usize = 64;

fn check(ok: bool, what: impl FnOnce() -> String) -> Result<(), ImageError> {
    if ok { Ok(()) } else { Err(ImageError(what())) }
}

impl Image {
    pub(crate) fn validate(&self) -> Result<(), ImageError> {
        self.validate_layout()?;
        self.validate_code()?;
        self.validate_lines()?;
        self.validate_graphics()?;
        self.validate_instruments()
    }

    fn validate_instruments(&self) -> Result<(), ImageError> {
        for (number, instrument) in self.assets.instruments.iter().enumerate() {
            check(instrument.is_valid(), || {
                format!("instrument {number} is malformed")
            })?;
        }
        Ok(())
    }

    fn validate_layout(&self) -> Result<(), ImageError> {
        let slots = self.memory_len as usize;
        check((2..=MAX_SLOTS).contains(&slots), || {
            format!("bad memory size {slots}")
        })?;
        check(self.init.len() <= slots, || {
            "too many initial values".into()
        })?;
        for region in &self.regions {
            let end = region.base.checked_add(region.len);
            check(end.is_some_and(|end| end <= self.memory_len), || {
                format!("`{}` lies outside memory", region.name)
            })?;
        }
        Ok(())
    }

    fn validate_code(&self) -> Result<(), ImageError> {
        let code = self.code.len();
        check(code <= MAX_CODE, || "too much code".into())?;
        check(self.code.last().is_some_and(Op::is_terminator), || {
            "the code runs off its end".into()
        })?;
        check((self.entry as usize) < code, || "bad entry point".into())?;
        for func in &self.funcs {
            check((func.entry as usize) < code, || {
                format!("function `{}` starts outside the code", func.name)
            })?;
        }
        let limits = Limits {
            slots: self.memory_len as usize,
            code,
            regions: self.regions.len(),
            messages: self.messages.len(),
        };
        for (pc, op) in self.code.iter().enumerate() {
            let mut ok = op.operands_valid(limits);
            if let Op::Hal { op, args, .. } = op {
                ok &= args.at() + op.params().len() <= limits.slots && op.is_on(self.target);
            }
            check(ok, || format!("instruction {pc} is out of range"))?;
        }
        Ok(())
    }

    fn validate_lines(&self) -> Result<(), ImageError> {
        let sorted = self.lines.windows(2).all(|pair| pair[0].pc < pair[1].pc);
        check(sorted, || "the line table is not sorted".into())?;
        let known = self
            .lines
            .iter()
            .all(|e| e.at.line == 0 || usize::from(e.at.file) < self.files.len());
        check(known, || "the line table names an unknown file".into())
    }

    fn validate_graphics(&self) -> Result<(), ImageError> {
        let assets = &self.assets;
        let bytes = assets.tiles.len();
        check(
            bytes.is_multiple_of(TILE_BYTES) && bytes / TILE_BYTES <= MAX_TILES,
            || format!("bad tile data size {bytes}"),
        )?;
        let space_fits = match self.target.kind() {
            Kind::Flat => assets.space == Space::default(),
            Kind::Space => space::fits(&assets.space),
        };
        check(space_fits, || {
            "the letters, textures or meshes are malformed".into()
        })?;
        check(assets.sprite_tiles.is_empty(), || {
            "PC programs have no separate sprite tiles".into()
        })?;
        check(assets.palette.len() <= Target::Pc.colors(), || {
            "too many colours".into()
        })?;
        check(assets.lines.len() <= MAX_LINES, || {
            "too many values for lines".into()
        })?;
        check(assets.sprites.len() <= MAX_SPRITES, || {
            "too many sprites".into()
        })?;
        check(assets.stages.len() <= Assets::MAX_STAGES, || {
            "too many stages".into()
        })?;
        for (number, stage) in assets.stages.iter().enumerate() {
            check(stage_fits(stage, bytes / TILE_BYTES), || {
                format!("stage {number} is malformed")
            })?;
        }
        let tiles = if assets.stages.is_empty() && assets.has_all_tiles() {
            bytes / TILE_BYTES
        } else {
            VIDEO_TILES
        };
        check(lettering_fits(&assets.lettering, tiles), || {
            "the letters are malformed".into()
        })?;
        check(assets.canvas.fits(tiles.min(CELL_TILES)), || {
            "the canvas is malformed".into()
        })?;
        for (number, sprite) in assets.sprites.iter().enumerate() {
            check(sprite_fits(sprite, tiles), || {
                format!("sprite {number} is malformed")
            })?;
        }
        check(assets.has_valid_streams(Target::Pc, VIDEO_TILES), || {
            "the frames of a sprite are malformed".into()
        })?;
        Ok(())
    }
}

fn stage_fits(stage: &Stage, tiles: usize) -> bool {
    let end = |first: u16, count: u16| usize::from(first) + usize::from(count);
    stage.palette.len() <= Target::Pc.colors()
        && stage.sprite_tiles.is_empty()
        && stage
            .still
            .as_ref()
            .is_none_or(|still| still.is_valid(Target::Pc))
        && stage.tiles.iter().all(|load| {
            end(load.from, load.count) <= tiles && end(load.to, load.count) <= VIDEO_TILES
        })
}

/// Whether there are no letters, or all of them, perhaps with tails, and the
/// tiles to draw them into; in a palette of cells, as a cell may be one of a letter even
/// if there are none.
fn lettering_fits(lettering: &Lettering, tiles: usize) -> bool {
    let pictures = lettering.pictures.len();
    let wanted = usize::from(lettering.tiles);
    let has_all = pictures.is_multiple_of(TILE_BYTES)
        && (LETTERS..=2 * LETTERS).contains(&(pictures / TILE_BYTES))
        && usize::from(lettering.first) + wanted <= tiles;
    usize::from(lettering.palette) < Target::Pc.cell_palettes().end
        && (has_all || pictures == 0 && wanted == 0)
}

fn sprite_fits(sprite: &SpriteImage, tiles: usize) -> bool {
    let side = |v: u8| (8..=64).contains(&v) && v.is_multiple_of(8);
    side(sprite.width)
        && side(sprite.height)
        && usize::from(sprite.palette) < Target::Pc.sprite_palettes().end
        && sprite.frames.iter().all(|frame| {
            frame.len() <= MAX_PIECES
                && frame.iter().all(|p| {
                    (1..=4).contains(&p.w)
                        && (1..=4).contains(&p.h)
                        && usize::from(p.tile) + usize::from(p.w) * usize::from(p.h) <= tiles
                })
        })
}
