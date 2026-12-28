//! Finding the program on the image of a PlayStation disc, as the console's own ROM does
//! it (psx-spx `cdromformat.md`, "CDROM ISO Volume Descriptors" and "CDROM ISO File and
//! Directory Descriptors", and `cdromfileformats.md`, "SYSTEM.CNF").

use rivet_machine::MachineError;

/// The bytes of a sector in an image, and where its data is.
const RAW: usize = 2352;
const DATA: std::ops::Range<usize> = 24..24 + 2048;

/// The first bytes of each sector.
const SYNC: [u8; 12] = [
    0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0,
];

/// The sector with the description of the disc, and where the first directory is in it.
const VOLUME: u32 = 16;
const ROOT: usize = 0x9C;

/// The largest image that is accepted: more than a disc of 80 minutes has.
const MOST: usize = 100 * 60 * 75 * RAW;

/// The largest file that is read: the memory of the console, with a header.
const LARGEST: usize = 0x20_0000 + 0x800;

/// Whether these bytes are the image of a disc.
pub(crate) fn is_disc(bytes: &[u8]) -> bool {
    bytes.starts_with(&SYNC)
}

/// The program that a console starts from the disc.
pub(crate) fn program(image: &[u8]) -> Result<Vec<u8>, MachineError> {
    let error = |message: &str| MachineError(message.into());
    if image.len() > MOST {
        return Err(error("too large to be a disc"));
    }
    let volume = sector(image, VOLUME).filter(|volume| volume[1..6] == *b"CD001");
    let volume = volume.ok_or_else(|| error("the disc has no files"))?;
    let missing = || error("the disc has no program that a PlayStation starts");
    let root = File::at(&volume[ROOT..]).and_then(|root| root.read(image));
    let root = root.ok_or_else(missing)?;
    let read = |name: &[u8]| File::named(&root, name)?.read(image);
    let settings = read(b"SYSTEM.CNF;1").ok_or_else(missing)?;
    let name = program_name(&settings).ok_or_else(missing)?;
    read(&name).ok_or_else(missing)
}

/// The data of a sector.
fn sector(image: &[u8], number: u32) -> Option<&[u8]> {
    let start = (number as usize).checked_mul(RAW)?;
    image.get(start..)?.get(DATA)
}

/// Where a file is, and its size.
struct File {
    at: u32,
    bytes: usize,
}

impl File {
    /// The one that a line of a directory describes.
    fn at(record: &[u8]) -> Option<File> {
        let word = |at: usize| Some(u32::from_le_bytes(*record.get(at..)?.first_chunk()?));
        Some(File {
            at: word(2)?,
            bytes: word(10)? as usize,
        })
    }

    fn named(mut directory: &[u8], name: &[u8]) -> Option<File> {
        loop {
            // The lines end with one of no length.
            let len = usize::from(*directory.first()?);
            let record = directory.get(..len).filter(|record| record.len() > 33)?;
            let named = record[33..].get(..record[32].into())?;
            if named.eq_ignore_ascii_case(name) {
                return File::at(record);
            }
            directory = &directory[len..];
        }
    }

    fn read(&self, image: &[u8]) -> Option<Vec<u8>> {
        if self.bytes > LARGEST {
            return None;
        }
        let sectors = self.bytes.div_ceil(DATA.len()) as u32;
        let mut data = Vec::new();
        for number in 0..sectors {
            data.extend(sector(image, self.at.checked_add(number)?)?);
        }
        data.truncate(self.bytes);
        Some(data)
    }
}

/// The name of the program in the first directory, from the line `BOOT = cdrom:\NAME;1`.
fn program_name(settings: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(settings).ok()?;
    let (_, value) = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("BOOT"))?;
    let path = value.split_whitespace().next()?;
    let (_, name) = path.split_once(':')?;
    Some(name.trim_start_matches('\\').into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIRECTORY: u32 = 20;
    const START: &[u8] = b"TCB = 4\r\nBOOT = cdrom:\\MAIN.EXE;1\r\n";

    /// A line of a directory.
    fn line(name: &[u8], at: u32, bytes: u32) -> Vec<u8> {
        let mut line = vec![0; 33];
        line[2..6].copy_from_slice(&at.to_le_bytes());
        line[10..14].copy_from_slice(&bytes.to_le_bytes());
        line[32] = name.len() as u8;
        line.extend(name);
        line.resize(line.len().next_multiple_of(2), 0);
        line[0] = line.len() as u8;
        line
    }

    /// An image with these sectors, and 30 in all.
    fn image(sectors: &[(u32, &[u8])]) -> Vec<u8> {
        let mut image = SYNC.to_vec();
        image.resize(30 * RAW, 0);
        for (number, data) in sectors {
            let start = *number as usize * RAW + DATA.start;
            image[start..start + data.len()].copy_from_slice(data);
        }
        image
    }

    /// A disc with these files, and what its settings say.
    fn disc(files: &[Vec<u8>], settings: &[u8]) -> Vec<u8> {
        let mut volume = b"\x01CD001".to_vec();
        volume.resize(ROOT, 0);
        volume.extend(line(&[0], DIRECTORY, 2048));
        let sectors: [(u32, &[u8]); 5] = [
            (VOLUME, &volume),
            (DIRECTORY, &files.concat()),
            (21, settings),
            (22, &[7; 2048]),
            (23, &[8; 2048]),
        ];
        image(&sectors)
    }

    fn files() -> Vec<Vec<u8>> {
        vec![
            line(&[0], DIRECTORY, 2048),
            line(b"MAIN.EXE;1", 22, 2050),
            line(b"SYSTEM.CNF;1", 21, START.len() as u32),
        ]
    }

    #[test]
    fn the_program_is_what_the_settings_say() {
        let disc = disc(&files(), START);
        assert!(is_disc(&disc));
        let program = program(&disc).expect("it is there");
        assert_eq!(program, [vec![7; 2048], vec![8; 2]].concat());
    }

    #[test]
    fn a_disc_that_is_broken_has_no_program() {
        let missing = |files: &[Vec<u8>], settings: &[u8]| {
            let error = program(&disc(files, settings)).expect_err("it is broken");
            assert!(error.0.contains("no program"), "{error}");
        };
        let main = |at, bytes| {
            let mut files = files();
            files[1] = line(b"MAIN.EXE;1", at, bytes);
            files
        };
        missing(&[], START);
        missing(&files()[..2], START);
        // Beyond the end, beyond all numbers, and more than a console has room for.
        missing(&main(29, 4096), START);
        missing(&main(u32::MAX, 4096), START);
        missing(&main(22, u32::MAX), START);
        missing(&[vec![1], files().concat()], START);
        missing(&[vec![255; 2048]], START);
        for settings in ["BOOT = MAIN.EXE", "BOOT", "BOOT =", "BOOT = cdrom:X;1"] {
            let mut files = files();
            files[2] = line(b"SYSTEM.CNF;1", 21, settings.len() as u32);
            missing(&files, settings.as_bytes());
        }
        let error = program(&image(&[])).expect_err("nothing is on it");
        assert!(error.0.contains("no files"), "{error}");
    }

    #[test]
    fn no_part_of_a_disc_makes_it_fail_badly() {
        let disc = disc(&files(), START);
        for end in (0..disc.len()).step_by(97) {
            let _ = program(&disc[..end]);
        }
        for number in [VOLUME, DIRECTORY, 21] {
            let start = number as usize * RAW + DATA.start;
            for at in start..start + 256 {
                for value in [0, 1, 33, 127, 255] {
                    let mut disc = disc.clone();
                    disc[at] = value;
                    let _ = program(&disc);
                }
            }
        }
    }
}
