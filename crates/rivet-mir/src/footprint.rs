//! How much of a console's memories a built program takes.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt;

use crate::assets::{Assets, LETTER_LAYER_TILES, SpriteImage};
use crate::census::Sheet;
use crate::{Global, Program, Target};

/// Bytes of a tile in video memory.
const TILE: u32 = 32;

/// A size as people read it, in units of 1024.
pub fn size(bytes: u32) -> String {
    let (unit, name) = match bytes {
        0..0x400 => return format!("{bytes} bytes"),
        0x400..0x10_0000 => (0x400, "KB"),
        _ => (0x10_0000, "MB"),
    };
    let tenths = (u64::from(bytes) * 10 + unit / 2) / unit;
    match (tenths / 10, tenths % 10) {
        (whole, 0) => format!("{whole} {name}"),
        (whole, tenth) => format!("{whole}.{tenth} {name}"),
    }
}

/// A memory that a program can run out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Memory {
    /// The cartridge.
    Rom,
    /// The memory of variables.
    WorkRam,
    /// The part of video memory that holds tiles.
    Tiles,
    /// The same for sprites, on a machine that keeps them apart.
    SpriteTiles,
    /// The part of video memory that holds textures, on a machine that draws without
    /// tiles.
    Textures,
    /// The sound processor's memory.
    SoundRam,
}

impl Memory {
    /// The name shown to people.
    pub const fn title(self) -> &'static str {
        match self {
            Memory::Rom => "ROM",
            Memory::WorkRam => "Work RAM",
            Memory::Tiles => "Tiles in video memory",
            Memory::SpriteTiles => "Sprite tiles in video memory",
            Memory::Textures => "Textures in video memory",
            Memory::SoundRam => "Sound memory",
        }
    }
}

/// What takes some of a memory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// The name shown to people.
    pub name: Cow<'static, str>,
    /// Its size.
    pub bytes: u32,
}

/// Something about a memory other than a size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remark {
    /// The name shown to people.
    pub name: String,
    /// What it is, with its unit.
    pub value: String,
}

/// One memory and what is in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    /// The memory.
    pub memory: Memory,
    /// Its size in bytes.
    pub capacity: u32,
    /// Everything in it; what is empty is left out.
    pub parts: Vec<Part>,
    /// What else there is to say about it.
    pub remarks: Vec<Remark>,
}

impl Area {
    /// A memory with these parts, given by name and size.
    pub fn new(
        memory: Memory,
        capacity: u32,
        parts: impl IntoIterator<Item = (&'static str, u32)>,
    ) -> Area {
        let parts = parts.into_iter().filter(|(_, bytes)| *bytes > 0);
        Area {
            memory,
            capacity,
            parts: parts
                .map(|(name, bytes)| Part {
                    name: name.into(),
                    bytes,
                })
                .collect(),
            remarks: Vec::new(),
        }
    }

    /// The bytes in use.
    pub fn used(&self) -> u32 {
        self.parts.iter().map(|part| part.bytes).sum()
    }

    /// How full it is, in hundredths, rounded up: 100 only if it is full or
    /// almost.
    pub fn percent(&self) -> u32 {
        let used = u64::from(self.used()) * 100;
        used.div_ceil(u64::from(self.capacity.max(1))) as u32
    }
}

impl fmt::Display for Area {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (used, capacity) = (size(self.used()), size(self.capacity));
        let title = self.memory.title();
        write!(f, "{title} {used} of {capacity} ({}%)", self.percent())
    }
}

/// The memories of a console, the cartridge first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footprint {
    /// Each memory the machine has.
    pub areas: Vec<Area>,
}

impl Footprint {
    /// The part of the footprint in one memory, if the machine has it.
    pub fn area(&self, memory: Memory) -> Option<&Area> {
        self.areas.iter().find(|area| area.memory == memory)
    }

    /// One line about the cartridge and the work RAM.
    pub fn summary(&self) -> String {
        let areas = [Memory::Rom, Memory::WorkRam].map(|memory| self.area(memory));
        let areas: Vec<String> = areas.into_iter().flatten().map(Area::to_string).collect();
        areas.join(", ")
    }
}

/// The bytes of a program's global variables, by whose they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variables {
    /// Those of the language's library.
    pub library: u32,
    /// Single variables of the game.
    pub single: u32,
    /// Its arrays, among them one for each field of a component.
    pub arrays: u32,
}

impl Variables {
    /// Counts a global that takes so many bytes.
    pub fn add(&mut self, global: &Global, bytes: u32) {
        // The names of the prelude begin like this; those of games may not.
        let sum = if global.name.starts_with("__") {
            &mut self.library
        } else if global.len.is_some() {
            &mut self.arrays
        } else {
            &mut self.single
        };
        *sum += bytes;
    }
}

/// The tables of a program that hold its sounds and songs, and all the others,
/// in bytes.
pub fn tables(program: &Program, bytes: impl Fn(&crate::Table) -> u32) -> [u32; 2] {
    let mut sizes = [0; 2];
    for table in &program.tables {
        let sound = matches!(table.name.as_str(), "__NOTES" | "__STEPS");
        sizes[usize::from(!sound)] += bytes(table);
    }
    sizes
}

/// The tiles of the rooms for the frames of streamed images in a stage.
fn rooms(assets: &Assets, stage: usize) -> impl Iterator<Item = u32> {
    let tiles = |image: &SpriteImage| {
        let pieces = image.frames.iter().flatten();
        pieces.map(|p| u32::from(p.w) * u32::from(p.h)).sum()
    };
    assets.streams_in(stage).map(tiles)
}

/// The tiles in video memory besides those that only sprites use, in the stage
/// that has the most of them. Some of a stage's tiles may lie where another
/// draws letters. On a Mega Drive those of sprites are here too.
pub fn tiles(assets: &Assets, target: Target, capacity: u32) -> Area {
    let range = |first: u16, count: u16| {
        let first = usize::from(first);
        first..first + usize::from(count)
    };
    let lettering = &assets.lettering;
    let letters = match lettering.layer {
        Some(_) => 0..0,
        None => range(lettering.first, lettering.tiles),
    };
    let canvas = 2 * u32::from(assets.canvas.tiles());
    let shared = target == Target::MegaDrive;
    let stages = assets.loaded_stages();
    // A picture that fills the screen takes whatever is left.
    let stages = stages.iter().enumerate();
    let stages = stages.filter(|(_, stage)| stage.still.is_none());
    let most = stages.map(|(number, stage)| {
        // Tile 0 is always there, and blank.
        let mut pictures = HashSet::from([0]);
        pictures.extend(stage.tiles.iter().flat_map(|l| range(l.to, l.count)));
        if shared {
            let pieces = assets.streams_in(number).flat_map(|image| &image.frames);
            let pieces = pieces.flatten();
            pictures.extend(pieces.flat_map(|p| range(p.tile, u16::from(p.w) * u16::from(p.h))));
        }
        let free = letters.clone().filter(|tile| !pictures.contains(tile));
        (number, pictures.len() as u32, free.count() as u32)
    });
    let most = most.max_by_key(|(_, pictures, letters)| pictures + letters);
    let (stage, pictures, letters) = most.unwrap_or_default();
    let parts = [
        ("Pictures", pictures * TILE),
        ("Letters", letters * TILE),
        ("Canvas", canvas * TILE),
    ];
    let layer = lettering.layer.map(|_| Remark {
        name: "Letters, in memory of their own".to_owned(),
        value: format!("{} tiles", lettering.tiles.min(LETTER_LAYER_TILES - 1)),
    });
    let room = lettering.tightest.iter().map(|tightest| Remark {
        name: "Room for letters, in the tightest stage".to_owned(),
        value: format!(
            "{} of {} tiles in `{}`",
            tightest.tiles, lettering.tiles, tightest.stage
        ),
    });
    let sheets = assets
        .census
        .remarks(stage, |sheet| shared || !sheet.is_sprite());
    Area {
        remarks: layer.into_iter().chain(room).chain(sheets).collect(),
        ..Area::new(Memory::Tiles, capacity, parts)
    }
}

/// The tiles in the memory that sprites have for themselves, in the stage that
/// has the most of them.
pub fn sprite_tiles(assets: &Assets, capacity: u32) -> Area {
    let stages = assets.loaded_stages();
    let sizes = stages.iter().enumerate().map(|(number, stage)| {
        let counts = stage.sprite_tiles.iter().map(|load| u32::from(load.count));
        (
            number,
            counts.chain(rooms(assets, number)).sum::<u32>() * TILE,
        )
    });
    let (stage, size) = sizes.max_by_key(|(_, size)| *size).unwrap_or_default();
    let mut area = Area::new(Memory::SpriteTiles, capacity, [("Pictures", size)]);
    area.remarks = assets.census.remarks(stage, Sheet::is_sprite);
    area
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{Canvas, Lettering, Load, Stage};

    #[test]
    fn a_memory_that_is_almost_full_says_so() {
        let area = |bytes| Area::new(Memory::Rom, 1000, [("A", bytes), ("B", 0)]);
        assert_eq!(area(0).percent(), 0);
        assert_eq!(area(1).percent(), 1);
        assert_eq!(area(990).percent(), 99);
        assert_eq!(area(991).percent(), 100);
        assert_eq!(area(5).parts.len(), 1, "nothing is empty");
    }

    #[test]
    fn sizes_are_short() {
        let sizes = [0, 1023, 1024, 0x5080, 0x1_0000, 0x40_0000, 0x18_0000];
        let words = [
            "0 bytes",
            "1023 bytes",
            "1 KB",
            "20.1 KB",
            "64 KB",
            "4 MB",
            "1.5 MB",
        ];
        assert_eq!(sizes.map(size), words);
        let area = Area::new(Memory::WorkRam, 0x1_0000, [("A", 0x8000)]);
        assert_eq!(area.to_string(), "Work RAM 32 KB of 64 KB (50%)");
    }

    #[test]
    fn the_fullest_stage_counts_and_shared_tiles_count_once() {
        let stage = |loads: &[(u16, u16)]| Stage {
            tiles: loads
                .iter()
                .map(|&(to, count)| Load { from: 1, to, count })
                .collect(),
            ..Stage::default()
        };
        let assets = Assets {
            // The second stage takes 4 of the 10 tiles for letters.
            stages: vec![stage(&[(1, 5)]), stage(&[(1, 5), (90, 14)])],
            lettering: Lettering {
                first: 100,
                tiles: 10,
                ..Lettering::default()
            },
            canvas: Canvas {
                width: 2,
                height: 3,
                ..Canvas::default()
            },
            ..Assets::default()
        };
        let area = tiles(&assets, Target::Snes, 1024 * TILE);
        let sizes: Vec<_> = area
            .parts
            .iter()
            .map(|p| (&*p.name, p.bytes / TILE))
            .collect();
        assert_eq!(sizes, [("Pictures", 20), ("Letters", 6), ("Canvas", 12)]);
    }
}
