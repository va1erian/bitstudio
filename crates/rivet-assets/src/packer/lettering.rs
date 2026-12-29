//! The tiles that letters of their own width are drawn into.

use rivet_mir::Target;
use rivet_mir::assets::{LETTER_LAYER_TILES, LETTERS, Lettering, Tightest};

use super::area::Area;
use super::budget::Size;
use super::layout::Part;
use super::tiles::{entries, tile};
use super::{LetterSheet, Packer};
use crate::AssetError;
use crate::encode::{TILE_BYTES, push_tile};
use crate::letters;
use crate::palette::Place;
use crate::sheet::Indexed;
use crate::stage_set::Stages;

/// Where letters are drawn.
///
/// Without stages, their tiles follow those of the sheets. With stages, they
/// are the last tiles that a cell can show, so that they have the same numbers
/// everywhere, and a stage may need the first of them for its sheets.
///
/// On a PC, and in a layer of their own, they are apart from all that and always there.
pub(super) struct Room {
    pub first: usize,
    tiles: usize,
    /// Whether they are beside the tiles of the sheets and not among them.
    apart: bool,
    /// For each stage, how many of the tiles its sheets take.
    pub taken: Vec<u16>,
}

impl Room {
    /// Finds the place among `cell_tiles`, once `area` has the tile sheets.
    pub fn new(packer: &Packer, cell_tiles: usize, area: &mut Area, sizes: &mut Vec<Size>) -> Room {
        let tiles = packer.letters.as_ref().map_or(0, |l| usize::from(l.tiles));
        let layer = packer.has_letter_layer();
        let apart = layer || packer.target == Target::Pc;
        let first = if tiles == 0 {
            0
        } else if layer {
            // Behind the blank tile. If that leaves no room for the last one, the first
            // is the blank one and taken.
            1.min(usize::from(LETTER_LAYER_TILES) - tiles)
        } else if apart {
            cell_tiles
        } else if packer.stages.is_empty() {
            sizes.push(("letters", Stages::one(0), tiles));
            area.run(tiles, Stages::one(0))
        } else {
            cell_tiles - tiles
        };
        Room {
            first,
            tiles,
            apart,
            taken: vec![u16::from(layer && first == 0); packer.stage_count()],
        }
    }

    /// Finds what each stage leaves, once `area` has everything that comes
    /// before the letters.
    pub fn measure(&mut self, packer: &Packer, area: &Area) -> Result<(), AssetError> {
        if self.apart {
            return Ok(());
        }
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

    /// Leaves the letters in stage `number` only `most` tiles, and at least one, as there
    /// is always one to draw into. Returns those they keep.
    pub fn shrink(&mut self, number: usize, most: usize) -> std::ops::Range<usize> {
        if self.apart || self.tiles == 0 {
            return 0..0;
        }
        let taken = self.tiles.saturating_sub(most.max(1));
        self.taken[number] = taken as u16;
        self.first + taken..self.first + self.tiles
    }

    /// The first of the stages that leave letters the fewest tiles, if the
    /// program has letters and stages.
    pub fn tightest(&self, packer: &Packer) -> Option<Tightest> {
        if self.tiles == 0 || self.apart {
            return None;
        }
        // Pictures leave what their text needs.
        let rooms = packer.stages.iter().zip(&self.taken);
        let rooms = rooms.filter(|(stage, _)| stage.still.is_none());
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
        (packer.stages.is_empty() && !self.apart).then(|| Part {
            stages: Stages::one(0),
            tiles: tiles.map(|at| (at, [0; 64])).collect(),
        })
    }
}

/// The colour of the letters' layer for each colour number of the font's `image`, whose
/// `colors` it has in this order.
fn layer_colors(image: &Indexed, colors: &[u8]) -> Vec<u8> {
    let mut numbers = vec![0; image.colors.len() + 1];
    for (number, &color) in (1..).zip(colors) {
        numbers[usize::from(color)] = number;
    }
    numbers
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
    let colors = &sheet.groups.colors[0];
    let layer = packer.has_letter_layer();
    let map = if layer {
        layer_colors(image, colors)
    } else {
        entries(image, colors, place)
    };
    let columns = image.width / 8;
    let paper = map[usize::from(image.pixels[0])];
    let mut pictures = Vec::new();
    let lines = letters.extents.iter().enumerate();
    let tails = lines.clone().filter(|(_, extent)| extent.tail);
    for (i, &extent) in lines.chain(tails.map(|(i, extent)| (i + LETTERS, extent))) {
        let pixels = tile(&image.pixels, image.width, i % columns, i / columns, &map);
        let pixels = letters::picture(&pixels, extent, paper);
        push_tile(&mut pictures, &pixels, packer.target);
        if layer {
            // The planes 2 and 3, which are empty.
            pictures.truncate(pictures.len() - TILE_BYTES / 2);
        }
    }
    Lettering {
        pictures,
        palette: place.palette as u8,
        first: room.first as u16,
        tiles: letters.tiles,
        layer: layer.then(|| {
            let entry = |i: usize| place.entries.get(i).copied().unwrap_or(0);
            std::array::from_fn(|i| (place.palette * 16) as u8 + entry(i))
        }),
        tightest: room.tightest(packer),
    }
}
