//! Collecting a program's sheets and laying them out for one target.

mod area;
mod budget;
mod canvas;
mod layout;
mod lettering;
mod palettes;
mod sprites;
mod stills;
mod tiles;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, LETTER_LAYER_PALETTE};

use crate::groups::{self, Groups};
use crate::letters::{self, Extent};
use crate::sheet::{Indexed, PALETTE_COLORS, screen_colors};
use crate::stage_set::Stages;
use crate::still::Screen;
use crate::{AssetError, Picture};

/// The most sprite images, and the most frames of one image.
const MAX_SPRITES: usize = 256;

/// The largest side of a sprite frame in pixels.
const MAX_FRAME_SIDE: u32 = 64;

/// The colours of the letters' layer, whose tiles have two planes.
const LAYER_COLORS: usize = 3;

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
    /// `cells[i]` is the native playfield cell showing sheet tile `i`.
    pub cells: Vec<u16>,
    /// Whether the cells are consecutive: `cells[i] == cells[0] + i`. They are
    /// unless the sheet needs more than one palette or has more than 256 tiles.
    pub consecutive: bool,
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
    /// For each stage, or the one that holds everything, how many of the tiles
    /// for letters it uses itself, counted from the first.
    pub letters_taken: Vec<u16>,
    /// The palette entry (1..=15) of each colour of the canvas.
    pub inks: Vec<u8>,
}

struct TileSheet {
    name: String,
    image: Indexed,
    /// Which tiles share a palette.
    groups: Groups,
    /// Whether its tiles are in video memory. Those of a font need not be if
    /// all its letters are drawn at their own width.
    shown: bool,
    /// Whether text consists of it, which is also there below a picture that leaves room.
    is_font: bool,
}

/// Letters of their own width.
struct LetterSheet {
    /// The font's sheet.
    font: TileSetId,
    extents: Vec<Extent>,
    /// The tiles to draw them into.
    tiles: u16,
    /// Whether they only ever go to the front layer.
    front_only: bool,
}

/// A bitmap the program draws into.
struct CanvasSheet {
    /// Its sides in tiles.
    width: u16,
    height: u16,
    /// Its different colours.
    colors: Vec<u16>,
    /// Which of them each colour the program gave is.
    inks: Vec<usize>,
}

struct SpriteSheet {
    name: String,
    image: Indexed,
    /// Frame size in pixels.
    width: usize,
    height: usize,
    /// How many different frames the program shows at once, if it says so.
    rooms: Option<usize>,
}

/// Sheets that are in video memory together.
struct Stage {
    name: String,
    tiles: Vec<TileSetId>,
    sprites: Vec<SpriteId>,
    /// The picture that is all there is to see, but for text.
    still: Option<Screen>,
}

/// Collects a program's graphics, then converts them for one target.
///
/// Playfield tiles are numbered first, after the blank tile 0, in the order
/// their sheets were added. Tiles are never merged or flipped, except in sheets
/// of more than 15 colours or 256 tiles, whose cells have to be looked up.
///
/// With [stages](Packer::stage), sheets that are never shown together may
/// share video memory and palettes.
pub struct Packer {
    target: Target,
    tile_sheets: Vec<TileSheet>,
    sprite_sheets: Vec<SpriteSheet>,
    stages: Vec<Stage>,
    /// Pictures that fill the screen: stages that come after all others.
    stills: Vec<Stage>,
    /// Stages beyond the most there may be, which nothing is laid out for.
    refused: Vec<Stage>,
    letters: Option<LetterSheet>,
    canvas: Option<CanvasSheet>,
}

impl Packer {
    /// An empty collection for `target`.
    pub fn new(target: Target) -> Packer {
        Packer {
            target,
            tile_sheets: Vec::new(),
            sprite_sheets: Vec::new(),
            stages: Vec::new(),
            stills: Vec::new(),
            refused: Vec::new(),
            letters: None,
            canvas: None,
        }
    }

    /// Adds a tile sheet (sides multiples of 8). Tiles number left to right,
    /// top to bottom. A tile has at most 15 colours, a sheet as many as all
    /// palettes hold.
    pub fn tiles(&mut self, name: &str, picture: &Picture) -> Result<TileSetId, AssetError> {
        let label = format!("tile sheet `{name}`");
        check_sheet(&label, picture)?;
        let image = Indexed::new(&label, picture, self.target, screen_colors(self.target))?;
        self.tile_sheets.push(TileSheet {
            name: name.to_string(),
            groups: groups::divide(&label, &image, self.target)?,
            image,
            shown: true,
            is_font: false,
        });
        Ok(TileSetId(self.tile_sheets.len() - 1))
    }

    /// Says that a sheet is the font of the program's text.
    pub fn font(&mut self, sheet: TileSetId) {
        self.tile_sheets[sheet.0].is_font = true;
    }

    /// Reserves `tiles` playfield tiles to draw the letters of `picture` into.
    /// It was added as the sheet `font`, has at least 96 tiles, and is itself in
    /// video memory if it is `shown`.
    ///
    /// With stages, `tiles` is the most: a stage that has less room for letters
    /// has fewer.
    ///
    /// The PC has tiles for letters beside the others. So does the Super Nintendo if they
    /// are `front_only` and have at most three colours: then they get a layer.
    pub fn letters(
        &mut self,
        font: TileSetId,
        picture: &Picture,
        tiles: u16,
        shown: bool,
        front_only: bool,
    ) -> Result<(), AssetError> {
        let sheet = &mut self.tile_sheets[font.0];
        if sheet.groups.colors.len() > 1 {
            return Err(AssetError::new(format!(
                "tile sheet `{}`: letters of their own width have at most {PALETTE_COLORS} colours",
                sheet.name
            )));
        }
        sheet.shown = shown;
        self.letters = Some(LetterSheet {
            font,
            extents: letters::extents(picture),
            tiles,
            front_only,
        });
        Ok(())
    }

    /// Whether letters are in a layer of their own.
    fn has_letter_layer(&self) -> bool {
        let fits = |letters: &LetterSheet| {
            let colors = &self.tile_sheets[letters.font.0].groups.colors[0];
            letters.front_only && colors.len() <= LAYER_COLORS
        };
        self.target == Target::Snes && self.letters.as_ref().is_some_and(fits)
    }

    /// The number of the first palette in the cells of pictures.
    fn first_palette(&self) -> u16 {
        if self.has_letter_layer() {
            LETTER_LAYER_PALETTE
        } else {
            0
        }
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
        let image = Indexed::new(&label, picture, self.target, PALETTE_COLORS)?;
        self.sprite_sheets.push(SpriteSheet {
            name: name.to_string(),
            image,
            width: width as usize,
            height: height as usize,
            rooms: None,
        });
        Ok(SpriteId(id))
    }

    /// Gives a sprite sheet video memory for only `rooms` different frames, at least 1,
    /// into which they are sent when they are drawn. It has no effect if the sheet has no
    /// more than those.
    pub fn stream(&mut self, sprite: SpriteId, rooms: u32) -> Result<(), AssetError> {
        let sheet = &mut self.sprite_sheets[usize::from(sprite.0)];
        if rooms == 0 {
            return Err(AssetError::new(format!(
                "sprite `{}`: at least 1 frame is on the screen at once",
                sheet.name
            )));
        }
        sheet.rooms = Some(rooms as usize);
        Ok(())
    }

    /// Adds a stage: sheets that are in video memory together. Once there is a
    /// stage, a sheet is only there in the stages that name it, or in all of
    /// them if none does.
    pub fn stage(
        &mut self,
        name: &str,
        tiles: &[TileSetId],
        sprites: &[SpriteId],
    ) -> Result<(), AssetError> {
        let stage = Stage {
            name: name.to_string(),
            tiles: tiles.to_vec(),
            sprites: sprites.to_vec(),
            still: None,
        };
        self.add_stage(stage)
    }

    /// Adds a stage, or a picture, if there may be one more.
    fn add_stage(&mut self, stage: Stage) -> Result<(), AssetError> {
        // A picture is beside a stage with everything else, also if the program names none.
        let game = usize::from(stage.still.is_some() && self.stages.is_empty());
        if game + self.stages.len() + self.stills.len() < Assets::MAX_STAGES {
            let list = match stage.still {
                Some(_) => &mut self.stills,
                None => &mut self.stages,
            };
            list.push(stage);
            return Ok(());
        }
        // Said once, however many there are too many.
        let first = self.refused.is_empty();
        self.refused.push(stage);
        if first {
            return Err(AssetError::new(format!(
                "a program has at most {} stages and pictures",
                Assets::MAX_STAGES
            )));
        }
        Ok(())
    }

    /// Lays everything out.
    pub fn finish(mut self) -> Result<Packed, AssetError> {
        self.make_stages_of_stills();
        let packing = self.palettes()?;
        layout::lay_out(&self, &packing)
    }

    /// How many stages there are; everything is in one if none was added.
    fn stage_count(&self) -> usize {
        self.stages.len().max(1)
    }

    /// The stages in which `named` finds a sheet; all of them if none does.
    ///
    /// A sheet that only a refused stage names is in none: in all of them it
    /// would take room that is not missing, and cause errors of its own.
    fn stages_with(&self, named: impl Fn(&Stage) -> bool + Copy) -> Stages {
        let stages = self.stages.iter().enumerate();
        let found = stages.filter(|(_, stage)| named(stage));
        let found = found.fold(Stages::NONE, |set, (i, _)| set | Stages::one(i));
        if found.is_empty() && !self.refused.iter().any(named) {
            self.stages_where(|stage| stage.still.is_none())
        } else {
            found
        }
    }

    /// The stages that `wanted` holds for, or the one that holds everything.
    fn stages_where(&self, wanted: impl Fn(&Stage) -> bool) -> Stages {
        if self.stages.is_empty() {
            return self.all_stages();
        }
        let stages = self.stages.iter().enumerate();
        let found = stages.filter(|(_, stage)| wanted(stage));
        found.fold(Stages::NONE, |set, (i, _)| set | Stages::one(i))
    }

    fn all_stages(&self) -> Stages {
        Stages::first(self.stage_count())
    }

    fn stages_of_tiles(&self, sheet: usize) -> Stages {
        if self.tile_sheets[sheet].is_font {
            return self.stages_where(Stage::has_text);
        }
        self.stages_with(|stage| stage.tiles.contains(&TileSetId(sheet)))
    }

    fn stages_of_sprite(&self, sheet: usize) -> Stages {
        self.stages_with(|stage| stage.sprites.iter().any(|id| usize::from(id.0) == sheet))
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
