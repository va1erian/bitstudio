//! Checks made before a ROM reaches a core, which assumes a sane one.

use rivet_machine::MachineError;

/// The largest cartridge accepted on either console.
const MAX_ROM: usize = 8 * 1024 * 1024;

/// ROMs are padded to whole blocks of this size.
const BLOCK: usize = 0x8000;

fn error(message: &str) -> MachineError {
    MachineError(message.into())
}

/// Checks a Mega Drive ROM and pads it.
///
/// The header layout is the one `genesis-components/src/cartridge.rs` reads:
/// the console name at `$100`, the region at `$1F0`.
pub(crate) fn mega_drive(mut rom: Vec<u8>) -> Result<Vec<u8>, MachineError> {
    if rom.len() < 0x200 {
        return Err(error("too short to be a Mega Drive ROM"));
    }
    if rom.len() > MAX_ROM {
        return Err(error("too large to be a Mega Drive ROM"));
    }
    if &rom[0x100..0x104] != b"SEGA" && &rom[0x100..0x105] != b" SEGA" {
        return Err(error("not a Mega Drive ROM: no SEGA header at $100"));
    }
    rom.resize(rom.len().next_multiple_of(BLOCK), 0);
    Ok(rom)
}

/// Checks a Super Nintendo ROM and drops a copier header.
///
/// The header offsets are those of `snes-core/src/memory/cartridge.rs`: LoROM
/// at `$7FC0`, HiROM at `$FFC0`, with the map mode at `+$15` and the reset
/// vector at `+$3C`.
pub(crate) fn snes(mut rom: Vec<u8>) -> Result<Vec<u8>, MachineError> {
    if rom.len() % BLOCK == 0x200 {
        rom.drain(..0x200);
    }
    if rom.len() < BLOCK {
        return Err(error("too short to be a Super Nintendo ROM"));
    }
    if rom.len() > MAX_ROM {
        return Err(error("too large to be a Super Nintendo ROM"));
    }
    let has_header = [0x7FC0, 0xFFC0].into_iter().any(|header| {
        rom.get(header..header + 0x40).is_some_and(|header| {
            let map_mode = header[0x15];
            let reset = u16::from_le_bytes([header[0x3C], header[0x3D]]);
            matches!(map_mode & 0xF0, 0x20 | 0x30) && reset >= 0x8000
        })
    });
    if !has_header {
        return Err(error("not a Super Nintendo ROM: no cartridge header"));
    }
    Ok(rom)
}
