//! The tiles that show the bitmap a program draws into.

use rivet_mir::assets::Canvas;

use super::area::Area;
use super::budget::Size;
use super::layout::Part;
use super::{CanvasSheet, Packer};
use crate::AssetError;
use crate::palette::Place;
use crate::sheet::PALETTE_COLORS;

impl Packer {
    /// Reserves the tiles of a canvas of `width` x `height` pixels (multiples
    /// of 8, at most 256x224) with 1 to 15 `colors` in the target's encoding.
    pub fn canvas(&mut self, width: u32, height: u32, colors: &[u16]) -> Result<(), AssetError> {
        let tiles = |side: u32, most: u16| {
            let tiles = u16::try_from(side / 8).ok()?;
            (side.is_multiple_of(8) && (1..=most).contains(&tiles)).then_some(tiles)
        };
        let sides = tiles(width, Canvas::MAX_WIDTH).zip(tiles(height, Canvas::MAX_HEIGHT));
        let Some((width, height)) = sides else {
            return Err(AssetError::new(format!(
                "the canvas is {width}x{height}; its sides must be multiples of 8 up to {}x{}",
                Canvas::MAX_WIDTH * 8,
                Canvas::MAX_HEIGHT * 8
            )));
        };
        if !(1..=PALETTE_COLORS).contains(&colors.len()) {
            return Err(AssetError::new(format!(
                "the canvas has between 1 and {PALETTE_COLORS} colours, not {}",
                colors.len()
            )));
        }
        // Colours that differ on one machine may be the same on another.
        let mut different: Vec<u16> = Vec::new();
        let mut inks = Vec::new();
        for color in colors {
            let known = different.iter().position(|c| c == color);
            inks.push(known.unwrap_or(different.len()));
            if known.is_none() {
                different.push(*color);
            }
        }
        self.canvas = Some(CanvasSheet {
            width,
            height,
            colors: different,
            inks,
        });
        Ok(())
    }
}

/// Finds the place of both sets of tiles; every stage has them.
pub(super) fn reserve(
    packer: &Packer,
    place: Option<&Place>,
    area: &mut Area,
    sizes: &mut Vec<Size>,
) -> Canvas {
    let Some((sheet, place)) = packer.canvas.as_ref().zip(place) else {
        return Canvas::default();
    };
    let mut canvas = Canvas {
        width: sheet.width,
        height: sheet.height,
        first: 0,
        palette: place.palette as u16,
    };
    let tiles = 2 * usize::from(canvas.tiles());
    canvas.first = area.run(tiles, packer.all_stages()) as u16;
    sizes.push(("canvas", packer.all_stages(), tiles));
    canvas
}

/// The palette entry of each colour the program gave.
pub(super) fn inks(packer: &Packer, place: Option<&Place>) -> Vec<u8> {
    let Some((sheet, place)) = packer.canvas.as_ref().zip(place) else {
        return Vec::new();
    };
    sheet.inks.iter().map(|&ink| place.entries[ink]).collect()
}

/// The tiles as they are at first: empty. Stages leave them as they are.
pub(super) fn part(packer: &Packer, canvas: Canvas) -> Option<Part> {
    let first = usize::from(canvas.first);
    let tiles = first..first + 2 * usize::from(canvas.tiles());
    packer.stages.is_empty().then(|| Part {
        stages: 1,
        tiles: tiles.map(|at| (at, [0; 64])).collect(),
    })
}
