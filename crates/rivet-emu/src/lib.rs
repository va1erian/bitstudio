//! Mega Drive and Super Nintendo ROMs as [`Machine`]s, on the jgenesis cores.
//!
//! Both consoles run as NTSC machines with two three-button (or plain) pads,
//! no borders and no overscan: the picture is 320x224 on Mega Drive and
//! 256x224 on Super Nintendo. Cartridge saves are not kept.

mod console;
mod host;
mod megadrive;
mod rom;
mod snes;

pub use megadrive::MegaDrive;
pub use snes::Snes;

use rivet_machine::{Machine, MachineError};
use rivet_mir::Target;

/// Loads `rom` into the console `target` names.
///
/// # Errors
///
/// When the ROM is not one of that console's, or `target` is not a console.
pub fn load(target: Target, rom: Vec<u8>) -> Result<Box<dyn Machine>, MachineError> {
    match target {
        Target::Pc => Err(MachineError("a PC game is not a console ROM".into())),
        Target::MegaDrive => Ok(Box::new(MegaDrive::new(rom)?)),
        Target::Snes => Ok(Box::new(Snes::new(rom)?)),
    }
}
