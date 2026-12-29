//! Pictures that fill the screen, in as many colours as each machine can show at once.

mod colors;
mod dither;
mod mega_drive;
mod memo;
mod memory;
mod palettes;
mod shades;
mod super_nintendo;

use rivet_mir::Target;
use rivet_mir::assets::{Load, Still};

use crate::{AssetError, Picture};
use colors::Rgb;

/// The side of a tile in pixels.
const SIDE: usize = 8;

/// The pixels of a tile, row by row.
type Tile = [Rgb; SIDE * SIDE];

/// The brightest part of a colour that every machine shows as black.
const BLACK: i32 = 4;

/// What a picture has to leave alone in a console's memories, for the text below it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Kept {
    /// Tiles of 32 bytes, by number.
    pub tiles: Vec<std::ops::Range<usize>>,
    /// Colours by their place in the palettes: of 64 on a Mega Drive and of 256 on a Super
    /// Nintendo. The picture may show them too.
    pub colors: Vec<(u8, u16)>,
    /// Whether letters have a layer, with its own part of video memory.
    pub letter_layer: bool,
}

/// A converted picture.
#[derive(Clone, Debug)]
pub(crate) struct Converted {
    pub still: Still,
    /// The palettes on a Mega Drive, with the kept colours; empty elsewhere.
    pub palette: Vec<u16>,
    /// What goes to video memory, in tiles of 32 bytes.
    pub bytes: Vec<u8>,
    /// Where, counted from the first of `bytes`.
    pub loads: Vec<Load>,
}

/// A picture as wide as a machine's screen.
#[derive(Clone, Debug, Hash)]
pub(crate) struct Screen {
    /// Its width and height in tiles.
    columns: usize,
    rows: usize,
    pixels: Vec<Rgb>,
}

impl Screen {
    /// Checks the size of `picture`, and takes the middle of it if the screen is narrower
    /// than others. What can be seen through is black. `label` names it in errors.
    pub fn new(label: &str, picture: &Picture, target: Target) -> Result<Screen, AssetError> {
        picture
            .check()
            .map_err(|error| AssetError::new(format!("{label}: {error}")))?;
        let wide = u32::from(Target::Pc.screen().0);
        let shown = u32::from(target.screen().0);
        let (width, height) = (picture.width, picture.height);
        if width != wide && width != shown {
            let also = if shown == wide {
                String::new()
            } else {
                format!(", or {shown} for the {} alone", target.title())
            };
            return Err(AssetError::new(format!(
                "{label} is {width} pixels wide; it must be {wide}{also}"
            )));
        }
        if !height.is_multiple_of(8) || !Still::allows_rows(height / 8) {
            return Err(AssetError::new(format!(
                "{label} is {height} pixels high; it must be {}, or a multiple of 8 up to {} to \
                 leave room for text below it",
                8 * u32::from(Still::ALL_ROWS),
                8 * u32::from(Still::MOST_ROWS_OVER_TEXT)
            )));
        }
        let left = ((width - shown) / 2) as usize;
        let lines = picture.pixels.chunks(width as usize);
        let pixels = lines.flat_map(|line| &line[left..left + shown as usize]);
        Ok(Screen {
            columns: shown as usize / SIDE,
            rows: height as usize / SIDE,
            pixels: pixels.map(|&pixel| over_black(pixel)).collect(),
        })
    }

    /// How many rows of tiles it has.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Converts it for `target`, beside what is `kept`. `label` names it in errors.
    pub fn convert(
        &self,
        label: &str,
        target: Target,
        kept: &Kept,
    ) -> Result<Converted, AssetError> {
        let of_a_console = |convert: fn(&Screen, &Kept) -> Result<Converted, AssetError>| {
            memo::known_or(self, target, kept, || convert(self, kept))
        };
        match target {
            Target::MegaDrive => of_a_console(mega_drive::convert),
            Target::Snes => of_a_console(super_nintendo::convert),
            _ => Ok(self.as_it_is()),
        }
        .map_err(|error| AssetError::new(format!("{label}: {error}")))
    }

    fn as_it_is(&self) -> Converted {
        let bytes = self.pixels.iter().flatten().map(|&part| part as u8);
        Converted {
            still: self.still(Vec::new(), bytes.collect()),
            palette: Vec::new(),
            bytes: Vec::new(),
            loads: Vec::new(),
        }
    }

    fn still(&self, colors: Vec<u16>, pixels: Vec<u8>) -> Still {
        Still {
            rows: self.rows as u8,
            colors,
            pixels,
        }
    }

    fn width(&self) -> usize {
        self.columns * SIDE
    }

    /// The tile of the pixel at `x`, `y`.
    fn tile_at(&self, x: usize, y: usize) -> usize {
        y / SIDE * self.columns + x / SIDE
    }

    /// What `all`, a value for each pixel, has for each tile, row by row.
    fn tiles_of<T: Copy + Default>(&self, all: &[T]) -> Vec<[T; SIDE * SIDE]> {
        let mut tiles = vec![[T::default(); SIDE * SIDE]; self.columns * self.rows];
        for (y, line) in all.chunks(self.width()).enumerate() {
            for (x, &value) in line.iter().enumerate() {
                tiles[self.tile_at(x, y)][y % SIDE * SIDE + x % SIDE] = value;
            }
        }
        tiles
    }
}

fn over_black([r, g, b, a]: [u8; 4]) -> Rgb {
    [r, g, b].map(|part| i32::from(part) * i32::from(a) / 255)
}

/// Whether a tile is black everywhere, which costs no memory and stays without a dot.
fn is_black(tile: &Tile) -> bool {
    tile.as_flattened().iter().all(|&part| part <= BLACK)
}

#[cfg(test)]
mod tests;
