//! Reducing one sheet to its colour set and colour numbers.

use rivet_mir::Target;

use crate::{AssetError, Picture};

/// Colours a palette holds besides the transparent entry 0.
pub(crate) const PALETTE_COLORS: usize = 15;

/// A sheet in the target's colours.
#[derive(Debug)]
pub(crate) struct Indexed {
    /// Width in pixels.
    pub width: usize,
    /// The different native colours, in order of first appearance.
    pub colors: Vec<u16>,
    /// Per pixel: 0 for transparent, else 1 + the position in `colors`.
    pub pixels: Vec<u8>,
}

impl Indexed {
    /// Quantises `picture` for `target`. `label` names the sheet in errors.
    pub fn new(label: &str, picture: &Picture, target: Target) -> Result<Self, AssetError> {
        let mut colors: Vec<u16> = Vec::new();
        // Counted past the limit so that the error can say by how much.
        let mut seen = vec![false; 1 << 16];
        let mut count = 0;
        let pixels = picture
            .pixels
            .iter()
            .map(|&[r, g, b, a]| {
                if a < 128 {
                    return 0;
                }
                let color = target.color([r, g, b]);
                if !std::mem::replace(&mut seen[usize::from(color)], true) {
                    count += 1;
                    if count <= PALETTE_COLORS {
                        colors.push(color);
                    }
                }
                let position = colors.iter().position(|&c| c == color);
                position.map_or(0, |p| p as u8 + 1)
            })
            .collect();
        if count > PALETTE_COLORS {
            return Err(too_many_colors(label, count, target));
        }
        Ok(Indexed {
            width: picture.width as usize,
            colors,
            pixels,
        })
    }

    /// The `width` x `height` rectangle at `x`, `y`, row by row.
    pub fn region(&self, x: usize, y: usize, width: usize, height: usize) -> Vec<u8> {
        (y..y + height)
            .flat_map(|row| &self.pixels[row * self.width + x..][..width])
            .copied()
            .collect()
    }
}

fn too_many_colors(label: &str, count: usize, target: Target) -> AssetError {
    let hint = match target {
        Target::MegaDrive => {
            "; the Mega Drive keeps only 8 levels of red, green and blue, so close shades merge"
        }
        Target::Pc | Target::Snes => "",
    };
    AssetError::new(format!(
        "{label} uses {count} different colours on the {}; at most {PALETTE_COLORS} \
         fit in a palette besides transparency{hint}",
        target.title()
    ))
}
