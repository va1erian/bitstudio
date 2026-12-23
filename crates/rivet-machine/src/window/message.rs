//! The screen that says why a game stopped. An exported game has no console,
//! so the window is the only place the player can read it.

/// An RGBA picture of `size` with `problem` written on it in the built-in
/// font. Text that does not fit is cut off at the bottom.
pub(super) fn picture(size: (u32, u32), problem: &str) -> Vec<u8> {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let mut pixels = [0, 0, 0, 255].repeat(width * height);
    let columns = (width / 8).saturating_sub(2);
    let text = format!("The game stopped:\n\n{problem}\n\nPress Escape to close.");
    let font = rivet_assets::font();
    for (row, line) in wrap(&text, columns).iter().enumerate() {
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
        let drawn = picture((320, 224), "index 9 is out of range \u{e9}");
        assert_eq!(drawn.len(), 320 * 224 * 4);
        assert!(drawn.chunks(4).any(|p| p == [255, 255, 255, 255]));
        for size in [(0, 0), (1, 1), (15, 9), (24, 17)] {
            let drawn = picture(size, "a long problem");
            assert_eq!(drawn.len(), (size.0 * size.1 * 4) as usize);
        }
    }
}
