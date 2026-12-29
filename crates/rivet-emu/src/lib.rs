//! Programs of consoles as [`Machine`]s: Mega Drive and Super Nintendo ROMs on the
//! jgenesis cores, PlayStation programs on the one of starpsx, Nintendo 64 cartridges on
//! the one of RustyN64.
//!
//! The first two run as NTSC machines with two three-button (or plain) pads,
//! no borders and no overscan: the picture is 320x224 on Mega Drive and
//! 256x224 on Super Nintendo. What a game saves on its
//! cartridge stays through a reset, and can be taken out and put in again.
//!
//! The PlayStation has a picture of 320x240. Its core has only the first pad
//! and the first memory card. The Nintendo 64 has the same picture, and two pads with a
//! stick.

mod card;
mod console;
mod disc;
mod host;
mod log;
mod megadrive;
mod nintendo64;
mod playstation;
mod rom;
mod snes;

pub use megadrive::MegaDrive;
pub use nintendo64::Nintendo64;
pub use playstation::PlayStation;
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
        Target::Pc | Target::Pc3d => Err(MachineError("a PC game is not a console ROM".into())),
        Target::MegaDrive => Ok(Box::new(MegaDrive::new(rom)?)),
        Target::Snes => Ok(Box::new(Snes::new(rom)?)),
        Target::Ps1 => Ok(Box::new(PlayStation::new(rom)?)),
        Target::Nintendo64 => Ok(Box::new(Nintendo64::new(rom)?)),
    }
}
