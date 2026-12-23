//! Collecting a program's sheets and laying them out for one target.

mod layout;

use rivet_mir::Target;
use rivet_mir::assets::Assets;

use crate::letters::{self, Extent};
use crate::palette::{self, PALETTES, Packing};
use crate::sheet::Indexed;
use crate::{AssetError, Picture};

/// The most sprite images, and the most frames of one image.
const MAX_SPRITES: usize = 256;

/// The largest side of a sprite frame in pixels.
const MAX_FRAME_SIDE: u32 = 64;

/// A tile sheet added to a [`Packer`]: its index in [`Packed::tile_sets`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileSetId(pub usize);

/// A sprite sheet added to a [`Packer`]: its index in
/// [`Assets::sprites`](rivet_mir::assets::Assets::sprites).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpriteId(pub u8);

/// Where a tile sheet ended up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileSet {
    /// `cells[i]` is the native playfield cell showing sheet tile `i`. The
    /// values are consecutive: `cells[i] == cells[0] + i`.
    pub cells: Vec<u16>,
}

/// The converted graphics of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    /// What the backend loads.
    pub assets: Assets,
    /// The playfield cells of each tile sheet, indexed by [`TileSetId`].
    pub tile_sets: Vec<TileSet>,
    /// The playfield cell of the first tile letters are drawn into, or 0.
    pub letter_cell: u16,
}

struct TileSheet {
    name: String,
    image: Indexed,
}

/// Letters of their own width.
struct LetterSheet {
    /// The font's sheet.
    font: TileSetId,
    extents: Vec<Extent>,
    /// The tiles to draw them into.
    tiles: u16,
}

struct SpriteSheet {
    name: String,
    image: Indexed,
    /// Frame size in pixels.
    width: usize,
    height: usize,
}

/// Collects a program's graphics, then converts them for one target.
///
/// Playfield tiles are numbered first, after the blank tile 0, in the order
/// their sheets were added. Tiles are never merged or flipped.
pub struct Packer {
    target: Target,
    tile_sheets: Vec<TileSheet>,
    sprite_sheets: Vec<SpriteSheet>,
    letters: Option<LetterSheet>,
}

impl Packer {
    /// An empty collection for `target`.
    pub fn new(target: Target) -> Packer {
        Packer {
            target,
            tile_sheets: Vec::new(),
            sprite_sheets: Vec::new(),
            letters: None,
        }
    }

    /// Adds a tile sheet (sides multiples of 8). Tiles number left to right,
    /// top to bottom.
    pub fn tiles(&mut self, name: &str, picture: &Picture) -> Result<TileSetId, AssetError> {
        let label = format!("tile sheet `{name}`");
        check_sheet(&label, picture)?;
        let image = Indexed::new(&label, picture, self.target)?;
        self.tile_sheets.push(TileSheet {
            name: name.to_string(),
            image,
        });
        Ok(TileSetId(self.tile_sheets.len() - 1))
    }

    /// Reserves `tiles` playfield tiles, after those of the sheets, to draw the
    /// letters of `picture` into. It was added as the sheet `font` and has at
    /// least 96 tiles.
    pub fn letters(&mut self, font: TileSetId, picture: &Picture, tiles: u16) {
        self.letters = Some(LetterSheet {
            font,
            extents: letters::extents(picture),
            tiles,
        });
    }

    /// Adds a sprite sheet cut into frames of `width` x `height` (multiples of
    /// 8, at most 64), left to right, top to bottom. At most 256 images of 256
    /// frames each.
    pub fn sprite(
        &mut self,
        name: &str,
        picture: &Picture,
        width: u32,
        height: u32,
    ) -> Result<SpriteId, AssetError> {
        let label = format!("sprite `{name}`");
        let id = u8::try_from(self.sprite_sheets.len()).map_err(|_| {
            AssetError::new(format!(
                "{label}: a program has at most {MAX_SPRITES} sprite images"
            ))
        })?;
        let valid = |side: u32| side.is_multiple_of(8) && (8..=MAX_FRAME_SIDE).contains(&side);
        if !valid(width) || !valid(height) {
            return Err(AssetError::new(format!(
                "{label}: frames are {width}x{height}; sides must be multiples of 8 \
                 up to {MAX_FRAME_SIDE}"
            )));
        }
        check_sheet(&label, picture)?;
        if !picture.width.is_multiple_of(width) || !picture.height.is_multiple_of(height) {
            return Err(AssetError::new(format!(
                "{label}: the {}x{} picture cannot be cut into {width}x{height} frames",
                picture.width, picture.height
            )));
        }
        let frames = (picture.width / width) * (picture.height / height);
        if frames as usize > MAX_SPRITES {
            return Err(AssetError::new(format!(
                "{label} has {frames} frames; at most {MAX_SPRITES} are allowed"
            )));
        }
        let image = Indexed::new(&label, picture, self.target)?;
        self.sprite_sheets.push(SpriteSheet {
            name: name.to_string(),
            image,
            width: width as usize,
            height: height as usize,
        });
        Ok(SpriteId(id))
    }

    /// Lays everything out.
    pub fn finish(self) -> Result<Packed, AssetError> {
        let packing = self.palettes()?;
        layout::lay_out(&self, &packing)
    }

    /// Shares the palettes between tile sheets, then sprite sheets.
    fn palettes(&self) -> Result<Packing, AssetError> {
        let tiles = self.tile_sheets.iter().map(|s| &s.image);
        let sprites = self.sprite_sheets.iter().map(|s| &s.image);
        let sets: Vec<&[u16]> = tiles.chain(sprites).map(|i| i.colors.as_slice()).collect();
        palette::pack(&sets).ok_or_else(|| {
            let names = self.tile_sheets.iter().map(|s| &s.name);
            let names = names.chain(self.sprite_sheets.iter().map(|s| &s.name));
            let list: Vec<String> = names
                .zip(&sets)
                .map(|(name, set)| format!("`{name}` ({} colours)", set.len()))
                .collect();
            AssetError::new(format!(
                "the graphics need more than {PALETTES} palettes of 15 colours; \
                 let these sheets share more colours: {}",
                list.join(", ")
            ))
        })
    }
}

fn check_sheet(label: &str, picture: &Picture) -> Result<(), AssetError> {
    picture
        .check()
        .map_err(|error| AssetError::new(format!("{label}: {error}")))?;
    if !picture.width.is_multiple_of(8) || !picture.height.is_multiple_of(8) {
        return Err(AssetError::new(format!(
            "{label} is {}x{}; both sides must be multiples of 8",
            picture.width, picture.height
        )));
    }
    Ok(())
}
