//! What `runtime/canvas.s` needs to know about the canvas of a program.

use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::Canvas;

use crate::BuildError;

/// Work RAM the canvas takes: its tiles, and two words for each line.
pub(crate) fn ram(canvas: Canvas) -> u32 {
    32 * u32::from(canvas.tiles()) + 4 * 8 * u32::from(canvas.height)
}

/// The constants of the runtime, for a canvas at `address` whose tiles have to
/// be among the first `tiles`.
pub(crate) fn constants(
    out: &mut String,
    canvas: Canvas,
    address: u32,
    tiles: usize,
) -> Result<(), BuildError> {
    if !canvas.fits(tiles) {
        let message = "the canvas is out of range";
        return Err(BuildError::Invalid(message.into()));
    }
    let begins = address + 32 * u32::from(canvas.tiles());
    let ends = begins + 2 * 8 * u32::from(canvas.height);
    for (name, value) in [
        ("canvas_ram", address),
        ("canvas_begins", begins),
        ("canvas_ends", ends),
        ("canvas_width", canvas.width.into()),
        ("canvas_height", canvas.height.into()),
        ("canvas_tiles", canvas.tiles().into()),
        ("canvas_first", canvas.first.into()),
        (
            "canvas_cell",
            Target::MegaDrive.cell(canvas.first, canvas.palette).into(),
        ),
    ] {
        let _ = writeln!(out, "{name} equ {value}");
    }
    Ok(())
}
