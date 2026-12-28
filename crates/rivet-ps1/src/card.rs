//! What a game's file on a memory card says of it: for the directory, and for the menu in
//! which people manage their cards. psx-spx `controllersandmemorycards.md`, "Memory Card
//! Data Format", describes both.

use rivet_mips::Item;
use rivet_mir::assets::Glyphs;

use crate::font;

/// The size of the pieces that a card is made of.
const SECTOR: usize = 128;
/// The size of a file is a multiple of this.
const BLOCK: u32 = 0x2000;
/// The most letters of a title.
const TITLE: usize = 32;
/// What is behind the letter on the icon: a dark blue.
const BEHIND: u16 = 10 << 10;

/// `!` to `/`, and in the same way below, in Shift-JIS as Python's codec has them, which
/// follows the tables of JIS X 0208. It has no straight quotation marks.
const SIGNS: [&[u16]; 4] = [
    &[
        0x8149, 0x8168, 0x8194, 0x8190, 0x8193, 0x8195, 0x8166, 0x8169, 0x816A, 0x8196, 0x817B,
        0x8143, 0x817C, 0x8144, 0x815E,
    ],
    // `:` to `@`
    &[0x8146, 0x8147, 0x8183, 0x8181, 0x8184, 0x8148, 0x8197],
    // `[` to the backquote
    &[0x816D, 0x815F, 0x816E, 0x814F, 0x8151, 0x814D],
    // `{` to `~`
    &[0x816F, 0x8162, 0x8170, 0x8160],
];

/// The first sectors of the file and its entry in the directory, for `runtime/card.s`.
pub fn items(title: &str, glyphs: &Glyphs) -> [Item; 4] {
    [
        Item::Label("card_title".into()),
        Item::Bytes([menu(title, glyphs), icon(title, glyphs)].concat()),
        Item::Label("card_entry".into()),
        Item::Bytes(entry(title)),
    ]
}

/// The entry of the directory: a file of one block.
fn entry(title: &str) -> Vec<u8> {
    let mut entry = vec![0; SECTOR];
    entry[0] = 0x51;
    entry[4..8].copy_from_slice(&BLOCK.to_le_bytes());
    entry[8..10].copy_from_slice(&[0xFF; 2]);
    let name = file_name(title);
    entry[10..10 + name.len()].copy_from_slice(name.as_bytes());
    entry[SECTOR - 1] = entry.iter().fold(0, |sum, byte| sum ^ byte);
    entry
}

/// The name of the file, by which the game finds it again. It has the form of those of
/// sold games, `BA` for America and a code of four letters and five digits, but its letters
/// are none that Sony gave away.
fn file_name(title: &str) -> String {
    // FNV-1a, so that titles that begin alike differ.
    let number = title.bytes().fold(0x811C_9DC5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let letters = title.chars().filter(char::is_ascii_alphanumeric).take(8);
    let letters: String = letters.map(|c| c.to_ascii_uppercase()).collect();
    format!("BARIVT-{:05}{letters}", number % 100_000)
}

/// The first sector: the title and the colours of the icon.
fn menu(title: &str, glyphs: &Glyphs) -> Vec<u8> {
    let mut menu = vec![0; SECTOR];
    // An icon that does not move, and one block.
    menu[..4].copy_from_slice(b"SC\x11\x01");
    let letters = title.chars().take(TITLE).flat_map(shift_jis);
    for (to, byte) in menu[4..4 + 2 * TITLE].iter_mut().zip(letters) {
        *to = byte;
    }
    let mut colors = font::colors(&glyphs.palette);
    colors.resize(16, 0);
    colors[0] = BEHIND;
    let colors = colors.into_iter().flat_map(u16::to_le_bytes);
    menu.splice(0x60.., colors);
    menu
}

/// The first letter of the title, twice as large.
fn icon(title: &str, glyphs: &Glyphs) -> Vec<u8> {
    let (letters, _) = glyphs.pictures.as_chunks::<32>();
    let number = title.bytes().find(u8::is_ascii_graphic);
    let number = number.map_or(0, |byte| usize::from(byte - b' '));
    let Some(letter) = letters.get(number) else {
        return vec![0; SECTOR];
    };
    let wide = |line: &[u8]| -> Vec<u8> {
        let pixels = line.iter().flat_map(|two| [two & 15, two >> 4]);
        pixels.map(|pixel| pixel * 0x11).collect()
    };
    let lines = letter.chunks(4).map(wide);
    lines.flat_map(|line| line.repeat(2)).collect()
}

/// A letter as the menu shows it. Those it may not have become spaces.
fn shift_jis(letter: char) -> [u8; 2] {
    let code = match letter {
        '0'..='9' => 0x824F + (letter as u16 - '0' as u16),
        'A'..='Z' => 0x8260 + (letter as u16 - 'A' as u16),
        'a'..='z' => 0x8281 + (letter as u16 - 'a' as u16),
        _ => {
            let sign = ['!', ':', '[', '{']
                .iter()
                .zip(SIGNS)
                .find_map(|(from, signs)| {
                    let at = (letter as usize).checked_sub(*from as usize)?;
                    signs.get(at)
                });
            *sign.unwrap_or(&0x8140)
        }
    };
    code.to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glyphs() -> Glyphs {
        let byte = |at: usize| (at / 32) as u8;
        Glyphs {
            pictures: (0..96 * 32).map(byte).collect(),
            palette: vec![0, 0x7FFF],
        }
    }

    #[test]
    fn a_title_is_written_in_wide_letters() {
        let of = |text: &str| -> Vec<u8> { text.chars().flat_map(shift_jis).collect() };
        assert_eq!(of("Az 09"), *b"\x82\x60\x82\x9a\x81\x40\x82\x4f\x82\x58");
        assert_eq!(of("!/:@"), *b"\x81\x49\x81\x5e\x81\x46\x81\x97");
        assert_eq!(of("[`{~"), *b"\x81\x6d\x81\x4d\x81\x6f\x81\x60");
        assert_eq!(of("é\u{7F}"), *b"\x81\x40\x81\x40");
        let long = menu(&"x".repeat(99), &glyphs());
        assert_eq!(long[4 + 2 * TITLE..0x60], [0; 28]);
        assert_eq!((long.len(), &long[..2]), (SECTOR, &b"SC"[..]));
        assert_eq!(long[0x60..0x66], [0, 0x28, 0xFF, 0x7F, 0, 0]);
    }

    #[test]
    fn the_icon_is_the_first_letter() {
        let picture = icon(" b", &glyphs());
        let number = b'b' - b' ';
        assert_eq!(picture.len(), SECTOR);
        assert_eq!(picture[..2], [(number & 15) * 0x11, (number >> 4) * 0x11]);
        for odd in ["", "é"] {
            assert_eq!(icon(odd, &glyphs()), [0; SECTOR]);
        }
    }

    #[test]
    fn a_file_has_a_name_of_its_own_and_an_entry_that_adds_up() {
        let names = ["Emberfall", "Emberfall Undergrounds", "", "é!"].map(file_name);
        assert!(names[1].starts_with("BARIVT-") && names[1].ends_with("EMBERFAL"));
        for (at, name) in names.iter().enumerate() {
            assert!((12..=20).contains(&name.len()), "{name}");
            assert!(!names[..at].contains(name));
        }
        let entry = entry("Emberfall");
        assert_eq!(entry.iter().fold(0, |sum, byte| sum ^ byte), 0);
        assert_eq!(entry[..10], [0x51, 0, 0, 0, 0, 0x20, 0, 0, 0xFF, 0xFF]);
        assert_eq!(entry[30], 0);
    }
}
