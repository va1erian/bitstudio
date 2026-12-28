//! What a program does with letters, which decides where they are in video memory.

use crate::{PRELUDE_FILE, Source};

/// What a program may do with letters, as far as its words tell.
#[derive(Clone, Copy)]
pub struct LetterUse {
    /// Puts those of the font in cells, with `front.text`, `front.number` or `letter`.
    /// A function or method of its own with such a name only costs it the tiles of the
    /// font.
    pub cells: bool,
    /// May bring those of their own width to the back layer: writes them there, or takes
    /// what is in a cell in front and puts something in one behind. Whatever is called
    /// `back` or `front` and has such a method is taken for it.
    pub back: bool,
}

impl LetterUse {
    pub fn of(sources: &[Source]) -> LetterUse {
        let mut cells = false;
        let [mut written, mut taken, mut put] = [false; 3];
        let own = (0..).zip(sources).filter(|(i, _)| *i != PRELUDE_FILE);
        for (i, source) in own {
            let (tokens, _) = rivet_syntax::lex(i, &source.text);
            cells |= tokens.windows(2).any(|pair| {
                matches!(pair[0].text, "text" | "number" | "letter") && pair[1].text == "("
            });
            for three in tokens.windows(3).filter(|three| three[1].text == ".") {
                match (three[0].text, three[2].text) {
                    ("back", "put" | "fill") => put = true,
                    ("back", method) if method.starts_with("write") => written = true,
                    ("front", "get") => taken = true,
                    _ => {}
                }
            }
        }
        LetterUse {
            cells,
            back: written || taken && put,
        }
    }
}
