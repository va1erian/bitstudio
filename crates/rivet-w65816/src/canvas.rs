//! What `runtime/canvas.s` and `shapes.s` need to know about the canvas of a program.

use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, Canvas};

/// The tiles background cells can show.
pub(crate) const CELL_TILES: usize = 1024;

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

/// Tables for shapes, and the code for the whole tiles of a row (see `shapes.s`).
pub(crate) fn code(assets: &Assets) -> String {
    let canvas = assets.canvas;
    let start = 32 * u32::from(assets.lettering.tiles);
    let width = u32::from(canvas.width);
    let mut out = String::new();
    let rows = 0..8 * u32::from(canvas.height);
    let row = |line| start + line / 8 * 32 * width + line % 8 * 2;
    words(&mut out, "canvas_rows", rows.map(row));
    let columns = 0..=8 * width;
    let from = |x: u32| (0xFF_u32 >> (x % 8)) * 0x101;
    words(&mut out, "canvas_tile", columns.clone().map(|x| x / 8 * 32));
    words(&mut out, "canvas_from", columns.clone().map(from));
    words(&mut out, "canvas_before", columns.map(|x| from(x) ^ 0xFFFF));
    chain(&mut out, "fill", canvas.width, |at| {
        format!("    sta.w {at},x\n")
    });
    chain(&mut out, "flip", canvas.width, |at| {
        format!("    lda.w {at},x\n    eor.b PATTERN\n    sta.w {at},x\n")
    });
    out
}

fn words(out: &mut String, label: &str, values: impl Iterator<Item = u32>) {
    let _ = writeln!(out, "{label}:");
    for value in values {
        let _ = writeln!(out, "    .word {value}");
    }
}

/// Code that colours the tiles behind the first one, the farthest first, and goes
/// on to `<name>_last`. The table `<name>_chain` says where to enter it if the last
/// tile, which is not among them, is so many behind the first.
fn chain(out: &mut String, name: &str, width: u16, tile: impl Fn(u16) -> String) {
    for at in (1..width).rev() {
        let _ = write!(out, "{name}_tile_{at}:\n{}", tile(32 * at));
    }
    let _ = writeln!(out, "{name}_tile_0:\n    jmp {name}_last");
    let _ = writeln!(out, "{name}_chain:\n    .word 0");
    for tiles in 1..=width {
        let _ = writeln!(out, "    .word {name}_tile_{} & $FFFF", tiles - 1);
    }
}
