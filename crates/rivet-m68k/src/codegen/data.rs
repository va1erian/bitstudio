//! Addresses, initial values, constant tables and graphics.

use std::collections::HashMap;
use std::fmt::Write as _;

use rivet_mir::assets::{Assets, Lettering, Load, MAX_LETTER_TILES, MapTables, SpriteImage, Stage};
use rivet_mir::{FuncId, Program, Target, Ty, pack};

use super::Gen;
use super::operand::absolute;
use crate::BuildError;

/// Tiles fit in video memory below plane A at `$C000`.
pub(crate) const MAX_TILES: usize = 0xC000 / 32;
/// All of video memory in tiles.
const ALL_TILES: usize = 0x1_0000 / 32;

fn directive(ty: Ty) -> &'static str {
    match ty {
        Ty::U8 => "dc.b",
        Ty::U16 | Ty::I16 => "dc.w",
        Ty::I32 => "dc.l",
    }
}

fn values(out: &mut String, directive: &str, values: impl Iterator<Item = i64>) {
    let values: Vec<String> = values.map(|v| v.to_string()).collect();
    for chunk in values.chunks(16) {
        let _ = writeln!(out, "    {directive} {}", chunk.join(","));
    }
}

impl Gen<'_> {
    /// Names every variable, for the listing, tools and tests: `g<n>` is a
    /// global and `l<f>_<n>` a local.
    pub(super) fn symbols(&mut self) {
        for (i, global) in self.program.globals.iter().enumerate() {
            let at = self.layout.globals[i];
            let name = global.name.escape_default();
            let _ = writeln!(self.out, "g{i} equ ${at:08X} ; {name}");
        }
        for (f, locals) in self.layout.locals.iter().enumerate() {
            for (i, at) in locals.iter().enumerate() {
                let _ = writeln!(self.out, "l{f}_{i} equ ${at:08X}");
            }
        }
        let _ = writeln!(self.out, "letter_ram equ ${:08X}", self.layout.letters);
        if !self.program.assets.lines.is_empty() {
            let _ = writeln!(self.out, "line_ram equ ${:08X}", self.layout.lines);
        }
        if self.program.assets.packed {
            let _ = writeln!(self.out, "pack_ram equ ${:08X}", self.layout.pack);
        }
        let _ = writeln!(self.out, "game_entry equ fn{}", self.program.entry.0);
        if let Some(FuncId(id)) = self.program.at_blank {
            let _ = writeln!(self.out, "blank_entry equ fn{id}\nblank_count equ l{id}_0");
        }
    }

    /// `game_init` copies initial values into the cleared RAM and sets up the
    /// registers that keep their values.
    pub(super) fn game_init(&mut self) {
        self.place("game_init");
        for (i, global) in self.program.globals.iter().enumerate() {
            let count = global
                .init
                .iter()
                .rposition(|&v| v != 0)
                .map_or(0, |last| last + 1)
                .min(usize::from(global.len.unwrap_or(1)));
            if count == 0 {
                continue;
            }
            let address = self.layout.globals[i];
            if global.len.is_none() {
                let size = super::operand::move_size(global.ty);
                let value = global.init[0];
                let at = absolute(address);
                self.asm(format_args!("move.{size} #{value},{at}"));
                continue;
            }
            let size = super::operand::op_size(global.ty);
            let again = self.label();
            self.asm(format_args!("lea init{i},a0"));
            self.asm(format_args!("lea {},a1", absolute(address)));
            self.asm(format_args!("move.w #{},d0", count - 1));
            self.place(&again);
            self.asm(format_args!("move.{size} (a0)+,(a1)+"));
            self.asm(format_args!("dbra d0,{again}"));
        }
        // Also for what interrupts the runtime, which uses them for itself.
        self.place("game_bases");
        self.load_bases();
        self.asm("rts");
    }

    fn constants(&mut self, number: usize) {
        let table = &self.program.tables[number];
        let _ = writeln!(self.out, "    even\ntbl{number}:");
        let data = table.data.iter().map(|&v| i64::from(v));
        values(&mut self.out, directive(table.ty), data);
    }

    /// Constant tables and the data `game_init` copies.
    pub(super) fn tables(&mut self) {
        self.out.push_str("    even\ngame_data:\n");
        let mut written = vec![false; self.program.tables.len()];
        if let Some(maps) = self.program.assets.maps {
            for (label, pool) in [
                ("map_places", maps.places),
                ("map_blocks", maps.blocks),
                ("map_cells", maps.cells),
            ] {
                // One behind the other, as `runtime/maps.s` counts through them.
                let _ = writeln!(self.out, "{label}:");
                for id in MapTables::used(&pool, &self.program.tables) {
                    written[id.index()] = true;
                    self.constants(id.index());
                }
            }
        }
        for i in (0..written.len()).filter(|&i| !written[i]) {
            self.constants(i);
        }
        for (i, global) in self.program.globals.iter().enumerate() {
            if global.len.is_none() || global.init.iter().all(|&v| v == 0) {
                continue;
            }
            let _ = writeln!(self.out, "    even\ninit{i}:");
            let data = global.init.iter().map(|&v| i64::from(v));
            values(&mut self.out, directive(global.ty), data);
        }
        self.out.push_str("    even\n");
    }
}

/// Tiles, stages and sprite descriptions, in the layouts that
/// `runtime/video.s` and `runtime/sprites.s` read: `sprite_table` holds a pointer per image to `width, height,
/// attribute, pieces, frames, bytes per frame` and then per frame the pieces
/// `dx, dy, w, h, size code, tile`.
pub(super) fn assets(out: &mut String, program: &Program) -> Result<(), BuildError> {
    let assets = &program.assets;
    let tiles = assets.tiles.len() / 32;
    let stages = assets.loaded_stages();
    let end = |first: u16, count: u16| usize::from(first) + usize::from(count);
    let fits = |stage: &Stage| {
        // A picture brings its plane and its sprites too.
        let most = if stage.still.is_some() {
            ALL_TILES
        } else {
            MAX_TILES
        };
        let still = stage.still.as_ref();
        still.is_none_or(|still| still.is_valid(Target::MegaDrive))
            && stage.tiles.iter().all(|load| {
                load.count > 0
                    && end(load.from, load.count) <= tiles
                    && end(load.to, load.count) <= most
            })
    };
    let whole = assets.tiles.len().is_multiple_of(32) && tiles <= 1 << 16;
    if !whole || !stages.iter().all(fits) {
        return Err(BuildError::Invalid(format!(
            "{} bytes of tiles: at most {MAX_TILES} tiles of 32 bytes fit",
            assets.tiles.len()
        )));
    }
    let _ = writeln!(out, "sprite_images equ {}", assets.sprites.len());
    out.push_str("    even\ntile_data:\n");
    let places = tiles_in_rom(out, assets, &stages);
    letters(out, &assets.lettering)?;
    if !assets.has_valid_lines() {
        let message = "the values for lines are too many or begin without zeros";
        return Err(BuildError::Invalid(message.into()));
    }
    out.push_str("    even\n");
    if !assets.lines.is_empty() {
        out.push_str("line_values:\n");
        values(out, "dc.w", assets.lines.iter().map(|&v| i64::from(v)));
    }
    out.push_str("stage_table:\n");
    for i in 0..stages.len() {
        let _ = writeln!(out, "    dc.l stage{i}");
    }
    let has_pictures = stages.iter().any(|stage| stage.still.is_some());
    for (i, one) in stages.iter().enumerate() {
        stage(out, i, one, &places, has_pictures);
    }
    out.push_str("sprite_table:\n");
    for i in 0..assets.sprites.len() {
        let _ = writeln!(out, "    dc.l image{i}");
    }
    for (i, image) in assets.sprites.iter().enumerate() {
        sprite(out, i, image)?;
    }
    Ok(())
}

/// Where the tiles of a load are in `tile_data`.
enum Places {
    /// As they are, all of them.
    Plain,
    /// In packed pieces: where each is, by its first tile.
    Packed(HashMap<usize, usize>),
}

impl Places {
    fn of(&self, load: &Load) -> usize {
        let first = usize::from(load.from);
        match self {
            Places::Plain => first * 32,
            Places::Packed(places) => places[&first],
        }
    }
}

/// Writes the tiles that `stages` load.
fn tiles_in_rom(out: &mut String, assets: &Assets, stages: &[Stage]) -> Places {
    if !assets.packed {
        values(out, "dc.b", assets.tiles.iter().map(|&b| i64::from(b)));
        return Places::Plain;
    }
    let loads = stages.iter().flat_map(|stage| &stage.tiles);
    let mut places = HashMap::new();
    let mut at = 0;
    for piece in pack::pieces(&assets.tiles, loads) {
        places.insert(piece.first, at);
        at += piece.packed.len();
        values(out, "dc.b", piece.packed.iter().map(|&b| i64::from(b)));
    }
    Places::Packed(places)
}

/// The command to write video memory from a tile on (Genesis Software Manual, "VDP
/// Control Port"): the upper two bits of the address are the lowest.
pub(crate) fn write_command(tile: u16) -> u32 {
    let address = u32::from(tile) * 32;
    0x4000_0000 | (address & 0x3FFF) << 16 | address >> 14
}

fn stage(out: &mut String, index: usize, stage: &Stage, places: &Places, has_pictures: bool) {
    let _ = writeln!(out, "stage{index}:");
    let colors = (0..64).map(|i| i64::from(stage.palette.get(i).copied().unwrap_or(0)));
    values(out, "dc.w", colors);
    if has_pictures {
        let rows = stage.still.as_ref().map_or(0, |still| still.rows);
        let _ = writeln!(out, "    dc.w {rows}");
    }
    let _ = writeln!(out, "    dc.w {}", stage.tiles.len());
    for load in &stage.tiles {
        let command = write_command(load.to);
        let source = places.of(load);
        let _ = writeln!(
            out,
            "    dc.l tile_data+{source},{command}\n    dc.w {}",
            load.count - 1
        );
    }
}

/// The letters `runtime/letters.s` draws, and the first tile they go to.
fn letters(out: &mut String, lettering: &Lettering) -> Result<(), BuildError> {
    let end = usize::from(lettering.first) + usize::from(lettering.tiles);
    if end > MAX_TILES || lettering.tiles > MAX_LETTER_TILES {
        let message = "the tiles for letters are out of range";
        return Err(BuildError::Invalid(message.into()));
    }
    let _ = writeln!(out, "letter_first equ {}", lettering.first);
    let _ = writeln!(out, "letter_count equ {}", lettering.tiles);
    let _ = writeln!(out, "letter_command equ {}", write_command(lettering.first));
    out.push_str("    even\nletter_pictures:\n");
    let bytes = lettering.pictures.iter().map(|&b| i64::from(b));
    values(out, "dc.b", bytes);
    Ok(())
}

fn sprite(out: &mut String, index: usize, image: &SpriteImage) -> Result<(), BuildError> {
    let pieces = image.frames.first().map_or(0, Vec::len);
    let regular = image.frames.iter().all(|f| f.len() == pieces);
    let sized = image
        .frames
        .iter()
        .flatten()
        .all(|p| (1..=4).contains(&p.w) && (1..=4).contains(&p.h) && p.tile < 0x800);
    if pieces == 0 || !regular || !sized || image.frames.len() > 256 || pieces > 80 {
        return Err(BuildError::Invalid(format!(
            "sprite image {index} is malformed"
        )));
    }
    let attribute = u16::from(image.palette & 3) << 13;
    let _ = writeln!(
        out,
        "image{index}:\n    dc.w {},{},{attribute},{},{},{}",
        image.width,
        image.height,
        pieces - 1,
        image.frames.len(),
        pieces * 12,
    );
    for piece in image.frames.iter().flatten() {
        let size = u16::from(piece.w - 1) << 2 | u16::from(piece.h - 1);
        let _ = writeln!(
            out,
            "    dc.w {},{},{},{},{},{}",
            piece.dx,
            piece.dy,
            8 * u16::from(piece.w),
            8 * u16::from(piece.h),
            size << 8,
            piece.tile,
        );
    }
    Ok(())
}
