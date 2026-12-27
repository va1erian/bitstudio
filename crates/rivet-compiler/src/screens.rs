//! How much of a tile sheet is ever on the screen at once, by the maps that say they are
//! drawn with it. It is only told to people, so that they know what fills video memory.

use std::collections::HashMap;

use rivet_assets::{Map, TileSet};
use rivet_mir::Target;
use rivet_mir::census::{Census, Content};

/// The maps of a program and the files of its sheets.
#[derive(Default)]
pub struct Screens {
    /// The most of a map that is seen at once, by the path of the sheet it names.
    maps: Vec<(String, Map)>,
    /// The path of each sheet, and its place among the tile sheets.
    sheets: Vec<(String, usize)>,
}

impl Screens {
    /// Takes note of a map, if it names its sheet.
    pub fn map(&mut self, map: Map) {
        if let Some(path) = map.tiles.clone() {
            self.maps.push((path, map));
        }
    }

    /// Takes note of the file of tile sheet `number`.
    pub fn sheet(&mut self, path: &str, number: usize) {
        if let Some(path) = Map::tiles_path(path) {
            self.sheets.push((path, number));
        }
    }

    /// Completes the `census`, whose first sheets are the `sets`.
    pub fn count(&self, target: Target, sets: &[TileSet], census: &mut Census) {
        for (path, number) in &self.sheets {
            let (Some(set), Some(sheet)) = (sets.get(*number), census.sheets.get_mut(*number))
            else {
                continue;
            };
            let maps = self.maps.iter().filter(|(of, _)| of == path);
            let most = maps.map(|(_, map)| most_seen(target, map, set)).max();
            sheet.content = Content::Tiles { on_screen: most };
        }
    }
}

/// The most different tiles of `set` within any screen of `map` and a border of a tile.
/// The cells of a map of larger blocks count as so many different tiles.
fn most_seen(target: Target, map: &Map, set: &TileSet) -> u32 {
    let (width, height) = target.screen();
    let block = map.block;
    // A screen that is scrolled by a part of a tile shows one more.
    let across = (width.div_ceil(block) + 1).min(map.width);
    let down = (height.div_ceil(block) + 1).min(map.height);
    // What the mirror images of a tile have in common.
    let looks = target.cell_flip_x() | target.cell_flip_y();
    let tile = |x, y| {
        let cell = map.get(x, y).filter(|&cell| cell != Map::EMPTY)?;
        if block > 8 {
            return Some(cell);
        }
        set.cells.get(usize::from(cell)).map(|cell| cell & !looks)
    };
    let mut most = 0;
    for top in 0..=map.height - down {
        let mut seen: HashMap<u16, u32> = HashMap::new();
        for x in 0..map.width {
            for y in top..top + down {
                if let Some(tile) = tile(x, y) {
                    *seen.entry(tile).or_default() += 1;
                }
                let gone = x.checked_sub(across).and_then(|x| tile(x, y));
                if let Some(tile) = gone
                    && let Some(count) = seen.get_mut(&tile)
                {
                    *count -= 1;
                    if *count == 0 {
                        seen.remove(&tile);
                    }
                }
            }
            most = most.max(seen.len());
        }
    }
    let tiles = u32::from(block / 8);
    most as u32 * tiles * tiles
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map of one row whose cells are all different, as wide as asked for.
    fn row(width: u16) -> Map {
        let mut map = Map::new(width, 1);
        (0..width).for_each(|x| assert!(map.set(x, 0, x)));
        map
    }

    fn set(cells: impl Iterator<Item = u16>) -> TileSet {
        TileSet {
            cells: cells.collect(),
            consecutive: false,
        }
    }

    #[test]
    fn a_screen_and_a_border_count() {
        let set = set(1..201);
        assert_eq!(most_seen(Target::MegaDrive, &row(200), &set), 41);
        assert_eq!(most_seen(Target::Snes, &row(200), &set), 33);
        assert_eq!(most_seen(Target::Snes, &row(20), &set), 20);
    }

    #[test]
    fn mirrored_and_repeated_tiles_count_once() {
        let flip = Target::Snes.cell_flip_x();
        let set = set((0..40).map(|n| (1 + n % 4) | if n % 2 == 0 { flip } else { 0 }));
        assert_eq!(most_seen(Target::Snes, &row(40), &set), 4);
    }

    #[test]
    fn a_block_is_as_many_tiles_as_it_covers() {
        let mut map = row(30);
        map.block = 64;
        // Five blocks of 64 pixels and a part of a sixth.
        let most = most_seen(Target::MegaDrive, &map, &set(0..0));
        assert_eq!(most, 6 * 64);
    }
}
