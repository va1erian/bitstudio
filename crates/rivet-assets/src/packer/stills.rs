//! Pictures that fill the screen, each of them a stage of its own.

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Load, Still};

use super::area::Area;
use super::layout::too_many_tiles;
use super::lettering::Room;
use super::{Packer, SpriteId, Stage, TileSetId};
use crate::encode::TILE_BYTES;
use crate::palette::Packing;
use crate::still::{Kept, Screen};
use crate::{AssetError, Picture};

/// The cells of a row on the widest screen.
const COLUMNS: usize = Target::Pc.screen().0 as usize / 8;

/// What messages call the only stage of a program that names none.
const GAME: &str = "the game";

impl Stage {
    /// Whether text is seen in it.
    pub(super) fn has_text(&self) -> bool {
        self.still
            .as_ref()
            .is_none_or(|screen| rows_below(screen) > 0)
    }
}

fn rows_below(screen: &Screen) -> usize {
    usize::from(Still::ALL_ROWS) - screen.rows()
}

impl Packer {
    /// Adds a picture that is shown by itself, with as many colours as the machine has. It
    /// is as wide as the screen, and has below it nothing or at least five rows for text.
    ///
    /// Pictures are stages, numbered after those of [`Packer::stage`]. If there are none of
    /// those, everything else becomes stage 0.
    pub fn picture(&mut self, name: &str, picture: &Picture) -> Result<(), AssetError> {
        let screen = Screen::new(&label(name), picture, self.target)?;
        self.add_stage(Stage {
            name: name.to_string(),
            tiles: Vec::new(),
            sprites: Vec::new(),
            still: Some(screen),
        })
    }

    pub(super) fn make_stages_of_stills(&mut self) {
        if !self.stills.is_empty() && self.stages.is_empty() {
            self.stages.push(Stage {
                name: GAME.to_string(),
                tiles: (0..self.tile_sheets.len()).map(TileSetId).collect(),
                sprites: (0..self.sprite_sheets.len())
                    .map(|number| SpriteId(number as u8))
                    .collect(),
                still: None,
            });
        }
        self.stages.append(&mut self.stills);
    }
}

fn label(name: &str) -> String {
    format!("picture `{name}`")
}

/// Converts the pictures for the room that `area` and the letters leave them, and puts them
/// into the stages of `assets`.
pub(super) fn add(
    packer: &Packer,
    packing: &Packing,
    area: &Area,
    letters: &mut Room,
    assets: &mut Assets,
) -> Result<(), AssetError> {
    for (number, stage) in packer.stages.iter().enumerate() {
        let Some(screen) = &stage.still else {
            continue;
        };
        // Below it, no more letters are seen than there are cells.
        let below = COLUMNS * rows_below(screen);
        let mut kept = Kept {
            letter_layer: packer.has_letter_layer(),
            ..Kept::default()
        };
        kept.tiles.push(letters.shrink(number, below));
        kept.tiles
            .extend(area.used_in(number).map(|tile| tile..tile + 1));
        if below > 0 {
            kept.colors = colors(packer, packing, number, assets.lettering.layer);
        }
        let converted = screen.convert(&label(&stage.name), packer.target, &kept);
        let converted = converted.map_err(|error| error.about(&stage.name))?;
        let first = assets.tiles.len() / TILE_BYTES;
        assets.tiles.extend(converted.bytes);
        if assets.tiles.len() / TILE_BYTES > 1 << 16 {
            return Err(too_many_tiles());
        }
        let stage = &mut assets.stages[number];
        stage.tiles.extend(converted.loads.into_iter().map(|load| {
            let from = load.from + first as u16;
            Load { from, ..load }
        }));
        if !converted.palette.is_empty() {
            stage.palette = converted.palette;
        }
        stage.still = Some(converted.still);
    }
    Ok(())
}

/// Where the colours of text are in a console's palettes: as the packer has placed them, and
/// those that the `layer` of the letters has once more as its colours 1 to 3.
fn colors(
    packer: &Packer,
    packing: &Packing,
    stage: usize,
    layer: Option<[u8; 3]>,
) -> Vec<(u8, u16)> {
    let palettes = &packing.stages[stage];
    let first = packer.first_palette() as u8 * 16;
    let mut found = Vec::new();
    for (palette, colors) in (0..).zip(palettes) {
        for (entry, color) in (1..).zip(colors) {
            found.extend(color.map(|color| (first + palette * 16 + entry, color)));
        }
    }
    for (number, place) in (1..).zip(layer.into_iter().flatten()) {
        let known = found.iter().find(|(at, _)| *at == first + place);
        found.extend(known.map(|&(_, color)| (number, color)));
    }
    found
}
