//! The tiles, and what each stage loads of them.

use std::fmt::Write as _;

use rivet_mir::assets::{Assets, Load};

use super::{SPRITE_TILES, bytes};
use crate::canvas::CELL_TILES;

/// Bytes of a planar tile.
const TILE: usize = 32;
/// The tiles of a block of the ROM. A transfer cannot cross into another bank,
/// so it never crosses a block either.
const BLOCK: usize = 512;

/// One of the two tile areas of video memory.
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
    let mut table = String::from("stage_data:\n");
    let mut blocks: Vec<String> = tiles.blocks().chain(sprite_tiles.blocks()).collect();
    for (number, stage) in stages.iter().enumerate() {
        if stage.palette.len() > 64 {
            return Err("too many colours".into());
        }
        let mut lines = Vec::new();
        for load in &stage.tiles {
            lines.extend(tiles.transfers(*load)?);
        }
        for load in &stage.sprite_tiles {
            lines.extend(sprite_tiles.transfers(*load)?);
        }
        let _ = writeln!(table, "    .word stage_{number} & $FFFF, ^stage_{number}");
        let mut record = format!("stage_{number}:\n");
        let mut palette = stage.palette.clone();
        palette.resize(64, 0);
        for row in palette.chunks(16) {
            let row: Vec<String> = row.iter().map(u16::to_string).collect();
            let _ = writeln!(record, "    .word {}", row.join(", "));
        }
        let _ = writeln!(record, "    .word {}\n{}", lines.len(), lines.join("\n"));
        // Each by itself, as those of many stages would not fit in one bank.
        blocks.push(record);
    }
    blocks.push(table);
    Ok(blocks)
}
