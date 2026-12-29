//! Checks made before a ROM reaches a core, which assumes a sane one.

use rivet_machine::MachineError;

/// The largest cartridge accepted on either console.
const MAX_ROM: usize = 8 * 1024 * 1024;

/// The largest save memory accepted: the cores make as much as a header asks for,
/// which can be gigabytes.
const MAX_SAVE: u32 = 1024 * 1024;

/// ROMs are padded to whole blocks of this size.
const BLOCK: usize = 0x8000;

fn error(message: &str) -> MachineError {
    MachineError(message.into())
}

/// Checks a Mega Drive ROM and pads it.
///
/// The header layout is the one `genesis-components/src/cartridge.rs` reads:
/// the console name at `$100`, the region at `$1F0`. Save memory is announced at
/// `$1B0` (`Ram::from_rom_header` in its `cartridge/external.rs`).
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
    if &rom[0x1B0..0x1B2] == b"RA" {
        let address =
            |at: usize| u32::from_be_bytes([rom[at], rom[at + 1], rom[at + 2], rom[at + 3]]);
        let length = address(0x1B8).checked_sub(address(0x1B4));
        if length.is_none_or(|length| length > 2 * MAX_SAVE) {
            return Err(error("the header asks for save memory that cannot be"));
        }
    }
    rom.resize(rom.len().next_multiple_of(BLOCK), 0);
    Ok(rom)
}

/// Checks a PlayStation program.
///
/// The header is the one that `sideload_exe` in `core/src/lib.rs` of starpsx reads: where
/// to begin at `$10`, where the program goes at `$18` and its size at `$1C`.
pub(crate) fn play_station(exe: &[u8]) -> Result<(), MachineError> {
    const HEADER: usize = 0x800;
    const MEMORY: u32 = 0x20_0000;
    if exe.len() < HEADER || &exe[..8] != b"PS-X EXE" {
        return Err(error("not a PlayStation program: no PS-X EXE at its start"));
    }
    let word = |at: usize| u32::from_le_bytes([exe[at], exe[at + 1], exe[at + 2], exe[at + 3]]);
    let (start, address, size) = (word(0x10), word(0x18), word(0x1C));
    if exe.len() - HEADER < size as usize {
        return Err(error("the PlayStation program is cut off"));
    }
    if size > MEMORY || address % MEMORY > MEMORY - size || start % 4 != 0 {
        return Err(error("the PlayStation program does not fit in the memory"));
    }
    Ok(())
}

/// Checks a Nintendo 64 cartridge.
///
/// The first four bytes are the ones that `RomFormat::detect` in
/// `crates/rustyn64-cart/src/lib.rs` of RustyN64 knows. The core also takes the two orders of
/// bytes that copiers wrote; nothing of ours makes those. The first 4 KiB are the header and
/// the program that starts the console (`hle_boot` in its `boot.rs`).
pub(crate) fn nintendo_64(cartridge: &[u8]) -> Result<(), MachineError> {
    const START: usize = 0x1000;
    /// As much of a cartridge as the console can address (`docs/cartridge-format.md` there).
    const LARGEST: usize = 64 * 1024 * 1024;
    if !cartridge.starts_with(&[0x80, 0x37, 0x12, 0x40]) {
        return Err(error(
            "not a Nintendo 64 cartridge: no $80371240 at its start",
        ));
    }
    if cartridge.len() < START {
        return Err(error("too short to be a Nintendo 64 cartridge"));
    }
    if cartridge.len() > LARGEST {
        return Err(error("too large to be a Nintendo 64 cartridge"));
    }
    Ok(())
}

/// A place for the header of a Super Nintendo ROM.
struct Place {
    at: usize,
    /// The map modes that belong there.
    modes: [u8; 2],
    /// Where the first 32 KiB with code are in the address space.
    code: u16,
}

const LOROM: Place = Place {
    at: 0x7FC0,
    modes: [0x20, 0x30],
    code: 0x8000,
};
const HIROM: Place = Place {
    at: 0xFFC0,
    modes: [0x21, 0x31],
    code: 0,
};

/// Whether a header has both marks that `guess_cartridge_type` in
/// `snes-core/src/memory/cartridge.rs` counts: its map mode, and a reset vector to a
/// `clc` or `sei`. The core never takes the other place then, unless that has both too.
fn scores(rom: &[u8], place: Place) -> bool {
    const CLC: u8 = 0x18;
    const SEI: u8 = 0x78;
    let Some(header) = rom.get(place.at..place.at + 0x40) else {
        return false;
    };
    let reset = u16::from_le_bytes([header[0x3C], header[0x3D]]);
    let first = reset.checked_sub(place.code);
    let first = first.and_then(|at| rom.get(usize::from(at)));
    place.modes.contains(&header[0x15]) && matches!(first, Some(&(CLC | SEI)))
}

/// Whether the core takes the ROM for one with an SA-1 (`check_for_lorom_coprocessor` in
/// `snes-core/src/memory/cartridge.rs`), whatever is at the other place for a header.
fn has_sa1(rom: &[u8]) -> bool {
    rom[LOROM.at + 0x15] == 0x23 && (0x33..0x36).contains(&rom[LOROM.at + 0x16])
}

/// Checks a Super Nintendo ROM and drops a copier header.
///
/// The header offsets are those of `snes-core/src/memory/cartridge.rs`: LoROM
/// at `$7FC0`, HiROM at `$FFC0`, with the map mode at `+$15` and the reset
/// vector at `+$3C`. At `+$18` is the logarithm of the save memory in KiB.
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
    // What is at `$7FC0` of a HiROM cartridge is a part of the game, and may look like
    // a header by chance.
    let places: &[usize] = if has_sa1(&rom) {
        &[LOROM.at]
    } else if scores(&rom, HIROM) && !scores(&rom, LOROM) {
        &[HIROM.at]
    } else {
        &[LOROM.at, HIROM.at]
    };
    let headers = places.iter().filter_map(|&at| rom.get(at..at + 0x40));
    let mut headers = headers.filter(|header| {
        let map_mode = header[0x15];
        let reset = u16::from_le_bytes([header[0x3C], header[0x3D]]);
        matches!(map_mode & 0xF0, 0x20 | 0x30) && reset >= 0x8000
    });
    let Some(header) = headers.next() else {
        return Err(error("not a Super Nintendo ROM: no cartridge header"));
    };
    let too_much = |header: &[u8]| u32::from(header[0x18]) > (MAX_SAVE / 1024).ilog2();
    if too_much(header) || headers.any(too_much) {
        return Err(error("the header asks for save memory that cannot be"));
    }
    Ok(rom)
}
