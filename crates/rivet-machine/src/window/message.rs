//! The screens that tell the player of a problem. An exported game has no
//! console, so the window is the only place to read it.

/// Says why the game stopped.
pub(super) fn stopped(size: (u32, u32), problem: &str) -> Vec<u8> {
    picture(
        size,
        &format!("The game stopped:\n\n{problem}\n\nPress Escape to close."),
    )
}

/// Says that a saved game is there and was not read, before the game begins.
/// `loaded` is whether another one was found in its stead.
pub(super) fn unread(size: (u32, u32), problem: &str, loaded: bool) -> Vec<u8> {
    let (what, go_on) = if loaded {
        (
            "A saved game could not be read, so another one, maybe older, was loaded.",
            "play on from that",
        )
    } else {
        ("Your saved game could not be read.", "play without it")
    };
    let text = format!(
        "{what}\n\nPress Escape to close and try again, or Enter to {go_on}. A game \
         is only saved over after it was copied to a file ending in .bak.\n\n{problem}"
    );
    picture(size, &text)
}

/// Says that a save failed during play.
pub(super) fn unsaved(size: (u32, u32), problem: &str) -> Vec<u8> {
    let text = format!(
        "Your game could not be saved.\n\nPress Enter (Start) to play on. What you \
         do is not kept until a save works.\n\n{problem}"
    );
    picture(size, &text)
}

/// Says that the last save failed as the window was closing.
pub(super) fn leaving(size: (u32, u32), problem: &str) -> Vec<u8> {
    let text = format!(
        "Your game could not be saved.\n\nClose the window again (Escape) to try \
         once more and leave, saved or not.\n\n{problem}"
    );
    picture(size, &text)
}

/// An RGBA picture of `size` with `text` written on it in the built-in font.
/// Text that does not fit is cut off at the bottom.
fn picture(size: (u32, u32), text: &str) -> Vec<u8> {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let mut pixels = [0, 0, 0, 255].repeat(width * height);
    let columns = (width / 8).saturating_sub(2);
    let font = rivet_assets::font();
    for (row, line) in wrap(text, columns).iter().enumerate() {
        for (column, c) in line.chars().enumerate() {
            // Characters outside the font show as `?`.
            let shown = u8::try_from(c)
                .ok()
                .filter(|c| c.is_ascii_graphic() || *c == b' ')
                .unwrap_or(b'?');
            let tile = usize::from(shown - b' ');
            let (left, top) = ((column + 1) * 8, (row + 1) * 8);
            if top + 8 > height {
                return pixels;
            }
            for y in 0..8 {
                for x in 0..8 {
                    let source = (tile / 16 * 8 + y) * font.width as usize + tile % 16 * 8 + x;
                    if let Some(&color) = font.pixels.get(source)
                        && color[3] > 0
                    {
                        let at = ((top + y) * width + left + x) * 4;
                        pixels[at..at + 4].copy_from_slice(&color);
                    }
                }
            }
        }
    }
    pixels
}

/// `text` as lines of at most `columns` characters, broken at spaces where a
/// word allows it.
fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            let used = line.chars().count();
            if used > 0 && used + 1 + word.len() <= columns {
                line.push(' ');
            } else if used > 0 {
                lines.push(std::mem::take(&mut line));
            }
            while word.len() > columns {
                lines.push(word.drain(..columns).collect());
            }
            line.extend(word);
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_break_at_spaces_and_long_words_are_cut() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("abcdefgh\n\nx", 3), ["abc", "def", "gh", "", "x"]);
    }

    #[test]
    fn the_problem_is_drawn_and_small_screens_are_safe() {
        let drawn = stopped((320, 224), "index 9 is out of range \u{e9}");
        assert_eq!(drawn.len(), 320 * 224 * 4);
        assert!(drawn.chunks(4).any(|p| p == [255, 255, 255, 255]));
        for size in [(0, 0), (1, 1), (15, 9), (24, 17)] {
            let drawn = unread(size, "a long problem", false);
            assert_eq!(drawn.len(), (size.0 * size.1 * 4) as usize);
        }
    }
}
