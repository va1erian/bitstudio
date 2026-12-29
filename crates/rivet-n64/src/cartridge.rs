//! The file of a cartridge: the code that starts the console, and the program as an ELF file.

use rivet_mips::Linked;

/// What a cartridge begins with: a header, and libdragon's IPL3, which the console runs
/// first. It is signed, as the console starts nothing else. It sets up the memory, and
/// brings the first ELF file that it finds at a multiple of [`PAGE`] (libdragon,
/// `boot/README.md`, "Using IPL3").
const START: &[u8] = include_bytes!("../boot/ipl3.z64");
const PAGE: usize = 256;

/// Where the header has a code of four letters, and what homebrew says there: `ED`, and in the
/// last byte that it saves in 32 KiB of memory with a battery and runs in all regions
/// (libdragon, `tools/ed64romconfig.c`).
const CODE: std::ops::Range<usize> = 0x3C..0x40;
const SAVES: [u8; 4] = *b"ED\0\x32";

/// Where the header has the name of the game, in letters that a menu shows (libdragon,
/// `tools/n64tool.c`).
const NAME: std::ops::Range<usize> = 0x20..0x34;

/// The bytes of the header of an ELF file, and of what it says of the one part that is loaded.
const ELF_HEADER: u32 = 52;
const PART: u32 = 32;
/// Where that part begins in the file: at an even place (`boot/README.md`).
const CONTENTS: u32 = 0x60;

/// Where the program begins for the main processor and the chip that copies from the
/// cartridge, whose first byte is at `10000000` (libdragon, `include/dma.h`).
pub const PROGRAM_AT: u32 = 0x1000_0000 + START.len().next_multiple_of(PAGE) as u32 + CONTENTS;

/// The cartridge with a program that is loaded to `base`, what comes right behind it, and
/// whether it has memory for saves.
pub fn file(title: &str, linked: &Linked, base: u32, behind: &[u8], saves: bool) -> Vec<u8> {
    let mut file = START.to_vec();
    file[NAME].fill(b' ');
    let letters = title
        .chars()
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' });
    let shown = letters.map(|c| if c.is_ascii_control() { b' ' } else { c });
    for (to, letter) in file[NAME].iter_mut().zip(shown) {
        *to = letter;
    }
    if saves {
        file[CODE].copy_from_slice(&SAVES);
    }
    file.resize(file.len().next_multiple_of(PAGE), 0);
    file.extend(elf(linked, base));
    file.extend(behind);
    file.resize(file.len().next_multiple_of(4), 0);
    file
}

/// The program as an ELF file for a MIPS processor whose highest byte comes first (System V
/// ABI, "ELF Header" and "Program Header"; the start code looks at no more than it needs).
fn elf(linked: &Linked, base: u32) -> Vec<u8> {
    const EXECUTABLE: u32 = 2 << 16;
    const MIPS: u32 = 8;
    const LOADED: u32 = 1;
    const ALL_MAY: u32 = 7;
    let size = linked.bytes.len() as u32;
    let mut file = b"\x7FELF\x01\x02\x01\0\0\0\0\0\0\0\0\0".to_vec();
    let header = [
        EXECUTABLE | MIPS,
        1,
        linked.symbols["start"],
        ELF_HEADER,
        0,
        0,
        ELF_HEADER << 16 | PART,
        1 << 16,
        0,
    ];
    let part = [LOADED, CONTENTS, base, base, size, size, ALL_MAY, 8];
    file.extend(
        header
            .iter()
            .chain(&part)
            .flat_map(|word| word.to_be_bytes()),
    );
    file.resize(CONTENTS as usize, 0);
    file.extend(&linked.bytes);
    file
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mips::{Processor, link, parse};

    #[test]
    fn a_cartridge_has_a_name_and_a_program_where_it_is_looked_for() {
        let items = parse("nop\nstart: j start").expect("it is right");
        let linked = link(items, 0x8000_0400, Processor::Vr4300).expect("it links");
        let file = file(
            "Käse in the moonlit garden",
            &linked,
            0x8000_0400,
            &[7; 4],
            true,
        );
        assert_eq!(file[..4], [0x80, 0x37, 0x12, 0x40]);
        assert_eq!(&file[NAME], b"K?se in the moonlit ");
        assert_eq!(&file[CODE], b"ED\0\x32");
        assert_eq!(file[PROGRAM_AT as usize - 0x1000_0000 + 12..][..4], [7; 4]);
        let elf = START.len().next_multiple_of(PAGE);
        assert_eq!(file[elf..][..6], *b"\x7FELF\x01\x02");
        let word = |at: usize| u32::from_be_bytes(file[elf + at..][..4].try_into().unwrap());
        assert_eq!(word(24), 0x8000_0404, "where it begins");
        let at = word(ELF_HEADER as usize + 4) as usize;
        assert_eq!(word(at + 4), 0x0800_0101, "the jump to there");
    }
}
