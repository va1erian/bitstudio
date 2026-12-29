//! The kinds of cartridges a program can be on.

use rivet_mir::Program;

use crate::BuildError;

/// A processor on the cartridge that the program runs on instead of the console's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    /// A second 65816 at 10.74 MHz, three times as fast as the console's.
    ///
    /// It reaches the cartridge and nothing in the console. So the program's memory is on
    /// the cartridge too, and the console's processor does what touches the console, when
    /// it is asked to: see `runtime/sa1.s`.
    Sa1,
}

/// What differs from one kind of cartridge to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cartridge {
    pub chip: Option<Chip>,
}

/// The names of the places the vectors point to.
pub(crate) struct Entries {
    pub reset: &'static str,
    pub blank: &'static str,
    pub interrupt: &'static str,
    pub crash: &'static str,
}

/// What the header says about a cartridge, and where it is.
pub(crate) struct Header {
    pub at: usize,
    /// How the console sees the ROM.
    pub map_mode: u8,
    /// What is on it beside the ROM.
    pub chipset: u8,
    /// Its RAM in KiB.
    pub ram_kib: usize,
}

/// The save memory of a cartridge without a chip.
const SAVE_KIB: usize = rivet_mir::SAVE_BYTES / 1024;

impl Cartridge {
    pub fn has_sa1(self) -> bool {
        self.chip == Some(Chip::Sa1)
    }

    /// The first of the two banks with the memory of the program: work RAM, or the RAM of
    /// the cartridge that both processors see at `$40` (fullsnes, "SNES Cart SA-1 Memory
    /// Map"; jgenesis `snes-coprocessors/src/sa1/bus.rs`).
    pub fn work_bank(self) -> u32 {
        if self.has_sa1() { 0x40 } else { 0x7E }
    }

    /// The address of the first 256 bytes: the SA-1 has them in its internal RAM, which
    /// the console sees at `$3000`.
    pub fn page(self) -> u32 {
        if self.has_sa1() {
            0x3000
        } else {
            self.work_bank() << 16
        }
    }

    /// The constants of the runtime.
    pub fn constants(self) -> String {
        let work = self.work_bank();
        let far = work + 1;
        let page = if self.has_sa1() { self.page() } else { 0 };
        format!(
            "WORK = ${work:02X}0000\nFAR = ${far:02X}0000\nWORK_BANKS = ${work:02X}{work:02X}\n\
             FAR_BANKS = ${far:02X}{far:02X}\nPAGE = ${page:04X}\n"
        )
    }

    pub fn entries(self) -> Entries {
        if self.has_sa1() {
            Entries {
                reset: "sa1_reset",
                blank: "sa1_blank",
                interrupt: "sa1_interrupt",
                crash: "sa1_crash",
            }
        } else {
            Entries {
                reset: "reset",
                blank: "nmi_entry",
                interrupt: "irq_entry",
                crash: "crash_entry",
            }
        }
    }

    /// Where bank 0 shows the byte of the ROM at `address`: its first 64 KiB are there from
    /// `$8000` on, with an SA-1 the lower half of them and else the upper one.
    pub fn in_bank_0(self, address: u32) -> u16 {
        if self.has_sa1() {
            address as u16 | 0x8000
        } else {
            address as u16
        }
    }

    /// fullsnes, "SNES Cartridge ROM Header" and "SNES Cart SA-1"; jgenesis takes a cartridge
    /// for one with an SA-1 by the same two bytes (`check_for_lorom_coprocessor` in
    /// `snes-core/src/memory/cartridge.rs`).
    pub fn header(self, saves: bool) -> Header {
        match self.chip {
            Some(Chip::Sa1) => Header {
                at: 0x7FC0,
                map_mode: 0x23,
                chipset: 0x34, // ROM, RAM and SA-1, without a battery
                ram_kib: 128,
            },
            None => Header {
                at: 0xFFC0,
                map_mode: 0x31,                           // HiROM, FastROM
                chipset: if saves { 0x02 } else { 0x00 }, // ROM, RAM and battery, or ROM only
                ram_kib: if saves { SAVE_KIB } else { 0 },
            },
        }
    }

    /// Says why `program` cannot be on this cartridge.
    ///
    /// The SA-1 is a prototype: what is refused here is written for one processor that
    /// does everything, and nobody has yet divided it between two.
    pub fn validate(self, program: &Program) -> Result<(), BuildError> {
        if !self.has_sa1() {
            return Ok(());
        }
        let missing = [
            (program.saves(), "saved games"),
            (program.sets_lines(), "values for single lines"),
            (program.has_spotlight(), "a spotlight"),
            (!program.assets.streams.is_empty(), "streamed sprites"),
        ];
        match missing.iter().find(|(used, _)| *used) {
            Some((_, what)) => Err(BuildError::Invalid(format!(
                "{what} on a cartridge with an SA-1, which has none yet"
            ))),
            None => Ok(()),
        }
    }
}
