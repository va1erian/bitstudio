//! The letters as the runtime sends them to video memory.

use rivet_mips::{Item, Value};
use rivet_mir::assets::{Glyphs, LETTERS};

/// The halfword of a line of video memory where the letters begin. Both buffers of the
/// picture are to the left.
const X: u32 = 640;
/// Letters in a row, as `runtime/letters.s` looks for them.
const COLUMNS: usize = 16;
/// The pixels of a letter's side.
const SIDE: usize = 8;
/// The lines that the letters take.
const HEIGHT: u32 = (LETTERS / COLUMNS * SIDE) as u32;
const COLORS: usize = 16;

/// What the runtime has to know of this, as its assembler reads it: the texture page,
/// counted in 64 halfwords (psx-spx `graphicsprocessingunitgpu.md`, "GP0(E1h)"), and the
/// place of the palette ("Clut Attribute").
pub fn constants() -> String {
    let (page, colors) = (X / 64, (HEIGHT << 6) | (X / 16));
    format!("FONT_PAGE = {page}\nFONT_COLORS = {colors}\n")
}

/// The words for `$1F801810` that put the letters and below them their colours into video
/// memory, between the labels `uploads` and `uploads_end`.
pub fn uploads(glyphs: &Glyphs) -> Vec<Item> {
    // Four pixels are in a halfword.
    let width = (COLUMNS * SIDE / 4) as u32;
    let mut words = vec![0xA000_0000, X, HEIGHT << 16 | width];
    words.extend(rows(&glyphs.pictures));
    words.extend([0xA000_0000, HEIGHT << 16 | X, 1 << 16 | COLORS as u32]);
    let colors = colors(&glyphs.palette);
    let (pairs, _) = colors.as_chunks::<2>();
    words.extend(
        pairs
            .iter()
            .map(|[a, b]| u32::from(*b) << 16 | u32::from(*a)),
    );
    let mut items = vec![Item::Label("uploads".into())];
    items.extend(
        words
            .into_iter()
            .map(|w| Item::Word(Value::Number(w as i32))),
    );
    items.push(Item::Label("uploads_end".into()));
    items
}

/// The lines of the letters side by side. A line of one is a word.
fn rows(pictures: &[u8]) -> Vec<u32> {
    let (words, _) = pictures.as_chunks::<4>();
    let mut rows = Vec::with_capacity(words.len());
    for letters in words.chunks(COLUMNS * SIDE) {
        for line in 0..SIDE {
            let line = letters.iter().skip(line).step_by(SIDE);
            rows.extend(line.map(|word| u32::from_le_bytes(*word)));
        }
    }
    rows
}

/// The colours of the letters. The console leaves out pixels whose colour is 0, so
/// that black has the highest bit, which means nothing in this use (psx-spx
/// `graphicsprocessingunitgpu.md`, "Texture Color Black Limitations"). Only the first
/// is to be left out.
fn colors(palette: &[u16]) -> Vec<u16> {
    let shown = |(entry, color): (usize, &u16)| match (entry, *color) {
        (1.., 0) => 0x8000,
        (_, color) => color,
    };
    palette.iter().enumerate().map(shown).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_lie_side_by_side() {
        // Each word is the number of its letter and its line.
        let word = |n: usize| [(n / SIDE) as u8, (n % SIDE) as u8, 0, 0];
        let pictures: Vec<u8> = (0..LETTERS * SIDE).flat_map(word).collect();
        let rows = rows(&pictures);
        assert_eq!(rows.len(), LETTERS * SIDE);
        for (at, word) in rows.iter().enumerate() {
            let (column, line) = (at % COLUMNS, at / COLUMNS);
            let letter = line / SIDE * COLUMNS + column;
            assert_eq!(*word, (letter | (line % SIDE) << 8) as u32, "word {at}");
        }
    }

    #[test]
    fn black_is_seen() {
        assert_eq!(colors(&[0, 0, 0x7FFF]), [0, 0x8000, 0x7FFF]);
    }
}
