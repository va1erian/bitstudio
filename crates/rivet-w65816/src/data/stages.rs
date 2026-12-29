//! The tiles, and what each stage loads of them.

use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Load, Stage};
use rivet_mir::pack::{self, Piece};

use super::{SPRITE_TILES, bytes, stills};
use crate::canvas::CELL_TILES;

/// Bytes of a planar tile.
const TILE: usize = 32;
/// The tiles of a block of the ROM. A transfer cannot cross into another bank,
/// so it never crosses a block either.
const BLOCK: usize = 512;

/// All of video memory in tiles, which a picture that fills the screen may have.
const ALL_TILES: usize = 0x1_0000 / TILE;

/// One of the two tile areas of video memory.
#[derive(Clone, Copy)]
struct Area<'a> {
    /// What the labels of its blocks begin with.
    label: &'a str,
    /// Its tiles in the ROM.
    tiles: &'a [u8],
    /// Its address in video memory, in words.
    start: usize,
    /// How many tiles it holds.
    size: usize,
}

impl Area<'_> {
    /// The area of the playfields' tiles as `stage` has it.
    fn for_stage(self, stage: &Stage) -> Self {
        let size = if stage.still.is_some() {
            ALL_TILES
        } else {
            self.size
        };
        Area { size, ..self }
    }

    fn blocks(&self) -> impl Iterator<Item = String> {
        let blocks = self.tiles.chunks(BLOCK * TILE).enumerate();
        blocks.map(|(i, data)| bytes(&format!("{}_{i}", self.label), data))
    }

    /// Lines of assembly with the transfers of one load.
    fn transfers(&self, load: Load) -> Result<Vec<String>, String> {
        let [mut from, mut to, count] = [load.from, load.to, load.count].map(usize::from);
        let (end, target_end) = (from + count, to + count);
        if end * TILE > self.tiles.len() || target_end > self.size {
            return Err(format!(
                "a stage loads more than the {} {} of video memory",
                self.size, self.label
            ));
        }
        let mut lines = Vec::new();
        while from < end {
            let (block, within) = (from / BLOCK, from % BLOCK);
            let count = (end - from).min(BLOCK - within);
            lines.push(format!(
                "    .word ({label}_{block} + {offset}) & $FFFF, ^{label}_{block}, {address}, {len}",
                label = self.label,
                offset = within * TILE,
                address = self.start + to * TILE / 2,
                len = count * TILE,
            ));
            from += count;
            to += count;
        }
        Ok(lines)
    }
}

/// The tiles of the playfields in packed pieces.
struct Packed {
    /// What is in each block of the ROM.
    blocks: Vec<Vec<u8>>,
    /// The pieces in the order of their tiles, with their block and where in it they are.
    places: Vec<(Piece, usize, usize)>,
}

impl Packed {
    fn new<'l>(area: &Area<'_>, loads: impl Iterator<Item = &'l Load> + Clone) -> Packed {
        let mut blocks: Vec<Vec<u8>> = vec![Vec::new()];
        let mut places = Vec::new();
        for piece in pack::pieces(area.tiles, loads) {
            if blocks[blocks.len() - 1].len() + piece.packed.len() > BLOCK * TILE {
                blocks.push(Vec::new());
            }
            let number = blocks.len() - 1;
            let block = &mut blocks[number];
            let at = block.len();
            block.extend(&piece.packed);
            places.push((piece, number, at));
        }
        Packed { blocks, places }
    }

    fn blocks(&self) -> Vec<String> {
        let blocks = self.blocks.iter().enumerate();
        blocks
            .map(|(i, data)| bytes(&format!("packed_tiles_{i}"), data))
            .collect()
    }

    /// The same as [`Area::transfers`], where a transfer has the pieces of one block.
    fn transfers(&self, load: Load) -> Vec<String> {
        let from = usize::from(load.from);
        let end = from + usize::from(load.count);
        let first = self
            .places
            .partition_point(|(piece, ..)| piece.first < from);
        let behind = self.places.partition_point(|(piece, ..)| piece.first < end);
        let runs = self.places[first..behind].chunk_by(|a, b| a.1 == b.1);
        runs.map(|run| {
            let (piece, block, offset) = &run[0];
            let tiles: usize = run.iter().map(|(piece, ..)| piece.tiles).sum();
            format!(
                "    .word (packed_tiles_{block} + {offset}) & $FFFF, ^packed_tiles_{block}, \
                 {}, {}",
                (usize::from(load.to) + piece.first - from) * TILE / 2,
                tiles * TILE,
            )
        })
        .collect()
    }
}

/// The blocks of all tiles, and `stage_data` as `runtime/video.s` describes
/// it.
pub(super) fn blocks(assets: &Assets) -> Result<Vec<String>, String> {
    // The addresses are those of `docs/architecture.md`, memory maps.
    let tiles = Area {
        label: "tiles",
        tiles: &assets.tiles,
        start: 0,
        size: CELL_TILES,
    };
    let sprite_tiles = Area {
        label: "sprite_tiles",
        tiles: &assets.sprite_tiles,
        start: 0x6000,
        size: SPRITE_TILES,
    };
    for area in [&tiles, &sprite_tiles] {
        if !area.tiles.len().is_multiple_of(TILE) {
            return Err(format!("{} must be whole", area.label));
        }
    }
    let stages = assets.loaded_stages();
    // Those that are wrong are found before any is packed.
    for stage in &stages {
        for load in &stage.tiles {
            tiles.for_stage(stage).transfers(*load)?;
        }
        if stage
            .still
            .as_ref()
            .is_some_and(|s| !s.is_valid(Target::Snes))
        {
            return Err("a picture that fills the screen is malformed".into());
        }
    }
    let has_stills = assets.stills().next().is_some();
    let loads = stages.iter().flat_map(|stage| &stage.tiles);
    let packed = assets.packed.then(|| Packed::new(&tiles, loads));
    let mut table = String::from("stage_data:\n");
    let mut blocks = match &packed {
        Some(packed) => packed.blocks(),
        None => tiles.blocks().collect(),
    };
    blocks.extend(sprite_tiles.blocks());
    for (number, stage) in stages.iter().enumerate() {
        if stage.palette.len() > Target::Snes.colors() {
            return Err("too many colours".into());
        }
        let mut lines = Vec::new();
        let mut packed_lines = Vec::new();
        for load in &stage.tiles {
            match &packed {
                Some(packed) => packed_lines.extend(packed.transfers(*load)),
                None => lines.extend(tiles.for_stage(stage).transfers(*load)?),
            }
        }
        for load in &stage.sprite_tiles {
            lines.extend(sprite_tiles.transfers(*load)?);
        }
        let _ = writeln!(table, "    .word stage_{number} & $FFFF, ^stage_{number}");
        let mut record = format!("stage_{number}:\n");
        let mut palette = stage.palette.clone();
        palette.resize(Target::Snes.colors(), 0);
        for row in palette.chunks(16) {
            let row: Vec<String> = row.iter().map(u16::to_string).collect();
            let _ = writeln!(record, "    .word {}", row.join(", "));
        }
        if has_stills {
            let place = match &stage.still {
                Some(still) => {
                    blocks.push(stills::record(number, still, assets));
                    format!("still_{number} & $FFFF, ^still_{number}")
                }
                None => "0, 0".to_string(),
            };
            let _ = writeln!(record, "    .word {place}");
        }
        if packed.is_some() {
            let (count, lines) = (packed_lines.len(), packed_lines.join("\n"));
            let _ = writeln!(record, "    .word {count}\n{lines}");
        }
        let _ = writeln!(record, "    .word {}\n{}", lines.len(), lines.join("\n"));
        // Each by itself, as those of many stages would not fit in one bank.
        blocks.push(record);
    }
    blocks.push(table);
    Ok(blocks)
}
