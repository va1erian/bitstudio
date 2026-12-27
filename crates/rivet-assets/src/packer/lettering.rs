//! The tiles that letters of their own width are drawn into.

use rivet_mir::assets::{LETTERS, Lettering, Tightest};

use super::area::Area;
use super::budget::Size;
use super::layout::Part;
use super::tiles::{entries, tile};
use super::{LetterSheet, Packer};
use crate::AssetError;
use crate::encode::push_tile;
use crate::letters;
use crate::palette::Place;
use crate::stage_set::Stages;

/// Where letters are drawn.
///
/// Without stages, their tiles follow those of the sheets. With stages, they
/// are the last tiles that a cell can show, so that they have the same numbers
/// everywhere, and a stage may need the first of them for its sheets.
pub(super) struct Room {
    pub first: usize,
    tiles: usize,
    /// For each stage, how many of the tiles its sheets take.
    pub taken: Vec<u16>,
}

impl Room {
    /// Finds the place among `cell_tiles`, once `area` has the tile sheets.
    pub fn new(packer: &Packer, cell_tiles: usize, area: &mut Area, sizes: &mut Vec<Size>) -> Room {
        let tiles = packer.letters.as_ref().map_or(0, |l| usize::from(l.tiles));
        let first = if tiles == 0 {
            0
        } else if packer.stages.is_empty() {
            sizes.push(("letters", Stages::one(0), tiles));
            area.run(tiles, Stages::one(0))
        } else {
            cell_tiles - tiles
        };
        Room {
            first,
            tiles,
            taken: vec![0; packer.stage_count()],
        }
    }

    /// Finds what each stage leaves, once `area` has everything that comes
    /// before the letters.
    pub fn measure(&mut self, packer: &Packer, area: &Area) -> Result<(), AssetError> {
        for (number, stage) in packer.stages.iter().enumerate() {
            let taken = area.end(number).saturating_sub(self.first);
            if self.tiles > 0 && taken >= self.tiles {
                return Err(AssetError::new(format!(
                    "stage `{}` leaves no tiles to draw letters into",
                    stage.name
                )));
            }
            self.taken[number] = taken as u16;
        }
        Ok(())
    }

    /// The first of the stages that leave letters the fewest tiles, if the
    /// program has letters and stages.
    pub fn tightest(&self, packer: &Packer) -> Option<Tightest> {
        if self.tiles == 0 {
            return None;
        }
        let rooms = packer.stages.iter().zip(&self.taken);
        let rooms = rooms.map(|(stage, &taken)| (&stage.name, self.tiles as u16 - taken));
        rooms
            .min_by_key(|&(_, tiles)| tiles)
            .map(|(stage, tiles)| Tightest {
                stage: stage.clone(),
                tiles,
            })
    }

    /// Takes the tiles from what is placed in `area` from now on.
    pub fn reserve(&self, area: &mut Area) {
        area.reserve(self.first..self.first + self.tiles);
    }

    /// The tiles as a program without stages has them at first: empty.
    pub fn part(&self, packer: &Packer) -> Option<Part> {
        let tiles = self.first..self.first + self.tiles;
        packer.stages.is_empty().then(|| Part {
            stages: Stages::one(0),
            tiles: tiles.map(|at| (at, [0; 64])).collect(),
        })
    }
}

/// The pictures of the letters, to be drawn into tiles from `first` on. Their
/// colours are where `place` put those of the font.
pub(super) fn pictures(
    packer: &Packer,
    letters: &LetterSheet,
    place: &Place,
    room: &Room,
) -> Lettering {
    let sheet = &packer.tile_sheets[letters.font.0];
    let image = &sheet.image;
    let map = entries(image, &sheet.groups.colors[0], place);
    let columns = image.width / 8;
    let paper = map[usize::from(image.pixels[0])];
    let mut pictures = Vec::new();
    let lines = letters.extents.iter().enumerate();
    let tails = lines.clone().filter(|(_, extent)| extent.tail);
    for (i, &extent) in lines.chain(tails.map(|(i, extent)| (i + LETTERS, extent))) {
        let pixels = tile(&image.pixels, image.width, i % columns, i / columns, &map);
        let pixels = letters::picture(&pixels, extent, paper);
        push_tile(&mut pictures, &pixels, packer.target);
    }
    Lettering {
        pictures,
        first: room.first as u16,
        tiles: letters.tiles,
        tightest: room.tightest(packer),
    }
}
