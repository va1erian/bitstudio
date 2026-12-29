//! What `runtime/letters.s` and `layer.s` need to know about the letters of a program.

use rivet_mir::Target;
use rivet_mir::assets::{LETTER_LAYER_TILES, Lettering, MAX_LETTER_TILES};

use crate::canvas::CELL_TILES;

/// Where the tiles of the letters' layer are in video memory, in words.
const LAYER_TILES: u32 = 0x5000;
/// What `layer.s` keeps: the map of the layer, a word for each row, a ring of 64 rows
/// and three words.
const LAYER_RAM: u32 = 0x1000 + 64 + 128 + 6;

/// Bytes of each tile that letters are drawn into.
pub(crate) fn tile_bytes(lettering: &Lettering) -> u32 {
    if lettering.layer.is_some() { 16 } else { 32 }
}

/// Work RAM for letters, at the start of bank `$7F`.
pub(crate) fn ram(lettering: &Lettering) -> u32 {
    let tiles = tile_bytes(lettering) * u32::from(lettering.tiles);
    tiles
        + if lettering.layer.is_some() {
            LAYER_RAM
        } else {
            0
        }
}

/// How much of each tile letters are drawn into. The planes 2 and 3 are its
/// second half; if no letter has them, they stay as empty as they began, and
/// drawing takes half as long.
fn drawn_bytes(lettering: &Lettering) -> u32 {
    let mut tiles = lettering.pictures.chunks(32);
    let empty = tiles.all(|tile| tile.iter().skip(16).all(|&b| b == 0));
    if lettering.layer.is_some() || empty {
        16
    } else {
        32
    }
}

/// The constants of the runtime.
pub(crate) fn constants(lettering: &Lettering) -> Result<String, String> {
    let room = match lettering.layer {
        Some(_) => usize::from(LETTER_LAYER_TILES),
        None => CELL_TILES,
    };
    let end = usize::from(lettering.first) + usize::from(lettering.tiles);
    if end > room || lettering.tiles > MAX_LETTER_TILES {
        return Err("the tiles for letters are out of range".into());
    }
    let (tile, first) = (tile_bytes(lettering), u32::from(lettering.first));
    let start = match lettering.layer {
        Some(_) => LAYER_TILES,
        None => 0,
    };
    let mut out = format!(
        "LETTER_VRAM = {}\nLETTER_SIZE = {}\nLETTER_BYTES = {}\nLINE_CHANNELS = {}\n",
        start + first * tile / 2,
        tile * u32::from(lettering.tiles),
        drawn_bytes(lettering),
        if lettering.layer.is_some() { 5 } else { 4 },
    );
    if let Some(colors) = lettering.layer {
        if colors
            .iter()
            .any(|&entry| usize::from(entry) >= 16 * Target::Snes.cell_palettes().end)
        {
            return Err("the colours of the letters are out of range".into());
        }
        let map = tile * u32::from(lettering.tiles);
        let [a, b, c] = colors.map(|entry| 2 * u32::from(entry));
        out.push_str(&format!(
            "LETTER_MAP = {map}\nLETTER_COLOUR_1 = {a}\nLETTER_COLOUR_2 = {b}\n\
             LETTER_COLOUR_3 = {c}\n"
        ));
    }
    Ok(out)
}
