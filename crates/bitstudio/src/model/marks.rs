//! Turning compiler places, which count bytes, into editor positions, which
//! count characters from zero.

use rivet_project::Place;

/// A span of one editor line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineSpan {
    /// The line, counting from 0.
    pub line: usize,
    /// The first character column.
    pub start: usize,
    /// One past the last character column; always past `start`.
    pub end: usize,
}

/// The part of `place` on its first line of `text`. The text may be newer
/// than the one the place was found in, so everything is clamped.
pub fn span(text: &str, place: &Place) -> LineSpan {
    let line = place.line.saturating_sub(1);
    let content = text.split('\n').nth(line).unwrap_or("");
    let start = place.column.saturating_sub(1);
    // The place's offsets count the file's bytes, CRLF and all, so only their
    // difference means something in this text.
    let bytes = place.end.saturating_sub(place.start);
    let length = content
        .char_indices()
        .skip(start)
        .scan(0, |taken, (_, c)| {
            let before = *taken;
            *taken += c.len_utf8();
            (before < bytes).then_some(())
        })
        .count();
    let end = (start + length).min(content.chars().count());
    LineSpan {
        line,
        start,
        end: end.max(start + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(text: &str, word: &str, line: usize, column: usize) -> Place {
        let start = text.find(word).unwrap();
        Place {
            file: "a".into(),
            start,
            end: start + word.len(),
            line,
            column,
            end_line: line,
            end_column: column + word.chars().count(),
        }
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let text = "a\nlet s = \"héé\" + wrong;\n";
        let found = span(text, &place(text, "wrong", 2, 17));
        assert_eq!(
            found,
            LineSpan {
                line: 1,
                start: 16,
                end: 21
            }
        );
    }

    #[test]
    fn a_span_over_lines_or_past_the_end_stays_on_its_line() {
        let text = "abc {\n}\n";
        let found = span(text, &place(text, "{\n}", 1, 5));
        assert_eq!(
            found,
            LineSpan {
                line: 0,
                start: 4,
                end: 5
            }
        );
        let gone = Place {
            file: "a".into(),
            start: 99,
            end: 120,
            line: 9,
            column: 3,
            end_line: 9,
            end_column: 24,
        };
        assert_eq!(
            span(text, &gone),
            LineSpan {
                line: 8,
                start: 2,
                end: 3
            }
        );
    }

    #[test]
    fn offsets_of_a_crlf_file_do_not_matter() {
        let text = "a\nb\nc\n  nope\n";
        let crlf = text.replace('\n', "\r\n");
        let found = span(text, &place(&crlf, "nope", 4, 3));
        assert_eq!((found.line, found.start, found.end), (3, 2, 6));
    }
}
