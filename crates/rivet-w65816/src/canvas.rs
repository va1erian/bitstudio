//! What `runtime/canvas.s` needs to know about the canvas of a program.

use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Canvas};

/// The tiles background cells can show.
const CELL_TILES: usize = 1024;

/// Work RAM behind the letters that the canvas takes: its tiles, and two words
/// for each row.
pub(crate) fn ram(canvas: Canvas) -> u32 {
    32 * u32::from(canvas.tiles()) + 4 * 8 * u32::from(canvas.height)
}

/// The constants of the runtime.
pub(crate) fn constants(assets: &Assets) -> Result<String, String> {
    let canvas = assets.canvas;
    if !canvas.fits(CELL_TILES) {
        return Err("the canvas is out of range".into());
    }
    let start = 32 * u32::from(assets.lettering.tiles);
    let bytes = 32 * u32::from(canvas.tiles());
    let lines = 8 * u32::from(canvas.height);
    Ok(format!(
        "CANVAS_RAM = {start}\nCANVAS_BYTES = {bytes}\nCANVAS_BEGINS = {}\nCANVAS_ENDS = {}\n\
         CANVAS_TILES = {}\nCANVAS_PIXELS = {}\nCANVAS_LINES = {lines}\nCANVAS_FIRST = {}\n\
         CANVAS_CELL = {}\n",
        start + bytes,
        start + bytes + 2 * lines,
        canvas.tiles(),
        8 * canvas.width,
        canvas.first,
        Target::Snes.cell(canvas.first, canvas.palette),
    ))
}

/// The address of each row, and the code that colours whole tiles of a row.
/// `chain_low` and `chain_high` say where to enter to colour so many of them.
pub(crate) fn code(assets: &Assets) -> String {
    let canvas = assets.canvas;
    let start = 32 * u32::from(assets.lettering.tiles);
    let mut out = String::from("canvas_rows:\n");
    for line in 0..8 * u32::from(canvas.height) {
        let row = line / 8 * 32 * u32::from(canvas.width) + line % 8 * 2;
        let _ = writeln!(out, "    .word {}", start + row);
    }
    let tiles = 1..canvas.width.max(1);
    for (name, plane, next) in [("low", 0, "canvas_middle"), ("high", 16, "canvas_end")] {
        // The label of a tile stands at the store that colours it.
        for tile in tiles.clone().rev() {
            let _ = writeln!(
                out,
                "chain_{name}_{tile}:\n    sta.w {},x",
                32 * tile + plane
            );
        }
        let _ = writeln!(out, "    jmp {next}\nchain_{name}:\n    .word 0");
        for tile in tiles.clone() {
            let _ = writeln!(out, "    .word chain_{name}_{tile} & $FFFF");
        }
    }
    out
}
