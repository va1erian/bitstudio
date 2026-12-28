//! The image of a disc with a program and its stages: a small ISO 9660 file system with
//! what the console wants of one (psx-spx `cdromformat.md`, "CDROM ISO Volume
//! Descriptors", and `cdromfileformats.md`, "SYSTEM.CNF").
//!
//! The sectors before it stay empty. On discs that are sold, there is a text and a picture
//! of the console's maker, which are not ours to write.

use crate::sector::{DATA, DATA_ONLY, LAST, sector};

/// Where things are, in sectors. The kernel looks for the first one; the others are where
/// they are on most discs.
const VOLUME: u32 = 16;
const TABLES: u32 = 18;
const ROOT: u32 = 22;
const SETTINGS: u32 = 23;
/// Where the stages begin. They are before the program, which has to know where they are.
pub const STAGES: u32 = 24;

/// Empty sectors at the end. The drive reads on for a moment after what was asked of it.
const TAIL: u32 = 150;

/// The name of the program, and what tells the console to start it.
const PROGRAM: &str = "MAIN.EXE;1";
const START: &str = "BOOT = cdrom:\\MAIN.EXE;1\r\nTCB = 4\r\nEVENT = 10\r\nSTACK = 801FFF00\r\n";

const FILE: u8 = 0;
const DIRECTORY: u8 = 2;

/// Something with a name on the disc.
struct Entry<'a> {
    name: &'a [u8],
    at: u32,
    bytes: u32,
    flags: u8,
}

/// A disc with a PS-EXE, and with the stages, which take whole sectors, from [`STAGES`] on.
pub fn image(title: &str, program: &[u8], stages: &[u8]) -> Vec<u8> {
    let program_at = STAGES + sectors(stages);
    let program_end = program_at + sectors(program);
    let root = Entry {
        name: &[0],
        at: ROOT,
        bytes: DATA as u32,
        flags: DIRECTORY,
    };
    let file = |name: &'static str, at, contents: &[u8]| Entry {
        name: name.as_bytes(),
        at,
        bytes: contents.len() as u32,
        flags: FILE,
    };
    let entries = [
        Entry { ..root },
        Entry { name: &[1], ..root },
        file(PROGRAM, program_at, program),
        file("STAGES.DAT;1", STAGES, stages),
        file("SYSTEM.CNF;1", SETTINGS, START.as_bytes()),
    ];
    let mut disc = Disc::default();
    disc.write(&vec![0; VOLUME as usize * DATA]);
    disc.write(&volume(title, program_end + TAIL, &root));
    disc.write(&[&[0xFF][..], b"CD001", &[1]].concat());
    let tables = [u32::to_le_bytes, u32::to_be_bytes].map(|order| table(order(ROOT)));
    for table in [&tables[0], &tables[0], &tables[1], &tables[1]] {
        disc.write(table);
    }
    let records = entries.iter().flat_map(|entry| record(entry, true));
    disc.write(&records.collect::<Vec<u8>>());
    disc.write(START.as_bytes());
    disc.write(stages);
    disc.write(program);
    disc.write(&vec![0; TAIL as usize * DATA]);
    disc.bytes
}

/// The text beside an image called `name` that says what is in it.
pub fn cue(name: &str) -> String {
    format!("FILE \"{name}\" BINARY\n  TRACK 01 MODE2/2352\n    INDEX 01 00:00:00\n")
}

/// How many sectors these bytes take.
pub fn sectors(bytes: &[u8]) -> u32 {
    bytes.len().div_ceil(DATA) as u32
}

#[derive(Default)]
struct Disc {
    bytes: Vec<u8>,
    sectors: u32,
}

impl Disc {
    /// Writes a file to the next sectors.
    fn write(&mut self, file: &[u8]) {
        let last = sectors(file).saturating_sub(1);
        for (n, data) in (0..).zip(file.chunks(DATA)) {
            let kind = if n == last { LAST } else { DATA_ONLY };
            self.bytes.extend(sector(self.sectors, kind, data));
            self.sectors += 1;
        }
    }
}

/// The description of the whole disc.
fn volume(title: &str, sectors: u32, root: &Entry<'_>) -> Vec<u8> {
    let mut volume = vec![0; DATA];
    // Texts are filled up with spaces, and times without a value with the digit 0.
    volume[0x08..0x48].fill(b' ');
    volume[0xBE..0x32D].fill(b' ');
    for time in [0x32D, 0x33E, 0x34F, 0x360] {
        volume[time..time + 16].fill(b'0');
    }
    let table = table([0; 4]).len() as u32;
    for (at, bytes) in [
        (0x00, &[1][..]),
        (0x01, b"CD001\x01"),
        (0x08, b"PLAYSTATION"),
        (0x28, &name(title)),
        (0x50, &both(sectors)),
        (0x78, &both_short(1)),
        (0x7C, &both_short(1)),
        (0x80, &both_short(DATA as u16)),
        (0x84, &both(table)),
        (0x8C, &TABLES.to_le_bytes()),
        (0x90, &(TABLES + 1).to_le_bytes()),
        (0x94, &(TABLES + 2).to_be_bytes()),
        (0x98, &(TABLES + 3).to_be_bytes()),
        (0x9C, &record(root, false)),
        (0x23E, b"PLAYSTATION"),
        (0x371, &[1]),
        (0x400, b"CD-XA001"),
    ] {
        volume[at..at + bytes.len()].copy_from_slice(bytes);
    }
    volume
}

/// A title in the characters that names of discs may have, and as short as they are.
fn name(title: &str) -> Vec<u8> {
    const MOST: usize = 8;
    let letters = title.bytes().filter(u8::is_ascii_alphanumeric);
    let letters = letters.map(|letter| letter.to_ascii_uppercase());
    let name: Vec<u8> = letters.take(MOST).collect();
    if name.is_empty() {
        b"RIVET".into()
    } else {
        name
    }
}

/// A line of a directory, which has more about the file if there is room for it.
fn record(entry: &Entry<'_>, is_whole: bool) -> Vec<u8> {
    /// Everyone may read and run it, and it has sectors of 2048 bytes.
    const FILE_RIGHTS: u16 = 0x0D55;
    const DIRECTORY_RIGHTS: u16 = 0x8D55;
    /// The first of a month: a build is the same whenever it is made.
    const TIME: [u8; 7] = [95, 1, 1, 0, 0, 0, 0];
    let mut record = vec![0, 0];
    record.extend(both(entry.at));
    record.extend(both(entry.bytes));
    record.extend(TIME);
    record.extend([entry.flags, 0, 0]);
    record.extend(both_short(1));
    record.push(entry.name.len() as u8);
    record.extend(entry.name);
    record.resize(record.len().next_multiple_of(2), 0);
    if is_whole {
        let rights = match entry.flags {
            DIRECTORY => DIRECTORY_RIGHTS,
            _ => FILE_RIGHTS,
        };
        record.extend([0; 4]);
        record.extend(rights.to_be_bytes());
        record.extend(b"XA");
        record.extend([0; 6]);
    }
    record[0] = record.len() as u8;
    record
}

/// The list of all directories, which has only the first one.
fn table(root: [u8; 4]) -> Vec<u8> {
    // The parent of the first is the first. Its number is 1 in the order of the bytes that
    // `root` has.
    let parent = if root[0] == 0 { [0, 1] } else { [1, 0] };
    [&[1, 0][..], &root, &parent, &[0, 0]].concat()
}

fn both(n: u32) -> [u8; 8] {
    (u64::from(n) | u64::from(n.swap_bytes()) << 32).to_le_bytes()
}

fn both_short(n: u16) -> [u8; 4] {
    (u32::from(n) | u32::from(n.swap_bytes()) << 16).to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sector::RAW;

    fn data(image: &[u8], number: u32) -> &[u8] {
        &image[number as usize * RAW + 24..][..DATA]
    }

    fn word(bytes: &[u8]) -> u32 {
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    #[test]
    fn files_are_found_as_the_console_does_it() {
        let (program, stages) = (vec![7; DATA * 3], vec![9; DATA * 2]);
        let image = image("The Caves: Part 2", &program, &stages);
        let volume = data(&image, VOLUME);
        assert_eq!(&volume[..6], b"\x01CD001");
        assert_eq!(&volume[0x28..0x32], b"THECAVES  ");
        assert_eq!(word(&volume[0x50..]) as usize * RAW, image.len());
        let mut root = data(&image, word(&volume[0x9C + 2..]));
        let mut found = Vec::new();
        while root[0] != 0 {
            let (record, rest) = root.split_at(root[0].into());
            let name = &record[33..][..record[32].into()];
            found.push((name, word(&record[2..]), word(&record[10..])));
            root = rest;
        }
        let expected: [(&[u8], u32, u32); 5] = [
            (&[0], ROOT, 2048),
            (&[1], ROOT, 2048),
            (b"MAIN.EXE;1", 26, 3 * 2048),
            (b"STAGES.DAT;1", 24, 2 * 2048),
            (b"SYSTEM.CNF;1", 23, START.len() as u32),
        ];
        assert_eq!(found, expected);
        assert!(data(&image, 23).starts_with(b"BOOT = cdrom:\\MAIN.EXE;1\r\n"));
        assert!(data(&image, 25).iter().all(|byte| *byte == 9));
        assert!(data(&image, 28).iter().all(|byte| *byte == 7));
    }

    #[test]
    fn numbers_are_there_in_both_orders() {
        assert_eq!(
            both(0x1234_5678),
            [0x78, 0x56, 0x34, 0x12, 0x12, 0x34, 0x56, 0x78]
        );
        assert_eq!(both_short(0x1234), [0x34, 0x12, 0x12, 0x34]);
        assert_eq!(table(ROOT.to_le_bytes()), [1, 0, 22, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(table(ROOT.to_be_bytes()), [1, 0, 0, 0, 0, 22, 0, 1, 0, 0]);
    }

    #[test]
    fn a_title_without_letters_has_a_name() {
        assert_eq!(name("!?"), b"RIVET");
        assert_eq!(name("é-caves"), b"CAVES");
    }
}
