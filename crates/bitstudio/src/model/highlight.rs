//! Rivet tokens as the classes an editor colours.

use rivet_syntax::{TokenKind, lex_line};
use std::ops::Range;
use xui_code_editor::{Highlighter, LineState, Token, TokenClass};
use xui_markdown::{CodeClass, CodeSpan};

/// Words that begin declarations. The compiler does not reserve them.
pub const DECLARATIONS: [&str; 15] = [
    "component",
    "resource",
    "system",
    "script",
    "start",
    "on",
    "event",
    "sprite",
    "tiles",
    "stage",
    "map",
    "sound",
    "music",
    "instrument",
    "font",
];

/// Highlights Rivet one line at a time.
#[derive(Clone, Copy, Debug, Default)]
pub struct RivetHighlighter;

impl Highlighter for RivetHighlighter {
    fn lex_line(&self, line: &str, state: &LineState) -> (Vec<Token>, LineState) {
        let (tokens, open) = classify(line, state.as_raw() != 0);
        // Token positions are bytes; the editor counts characters.
        let mut chars = 0;
        let mut byte = 0;
        let mut column = |upto: usize| {
            chars += line[byte..upto].chars().count();
            byte = upto;
            chars
        };
        let mut found = Vec::with_capacity(tokens.len());
        for (class, bytes) in tokens {
            let start = column(bytes.start);
            let end = column(bytes.end);
            found.push(Token { class, start, end });
        }
        (found, LineState::from_raw(u64::from(open)))
    }
}

/// Colours the programs in the guide like the code editor's.
impl xui_markdown::Highlighter for RivetHighlighter {
    fn line(&self, lang: &str, line: &str, state: u32) -> (Vec<CodeSpan>, u32) {
        // Rivet is marked as Rust, which is what GitHub knows how to colour.
        if lang != "rust" {
            return (Vec::new(), 0);
        }
        let (tokens, open) = classify(line, state != 0);
        let spans = tokens.into_iter().filter_map(|(class, range)| {
            let class = match class {
                TokenClass::Keyword => CodeClass::Keyword,
                TokenClass::Function => CodeClass::Function,
                TokenClass::Number => CodeClass::Number,
                TokenClass::String => CodeClass::String,
                TokenClass::Comment => CodeClass::Comment,
                _ => return None,
            };
            Some(CodeSpan { range, class })
        });
        (spans.collect(), u32::from(open))
    }
}

/// The classes of a line's tokens and their bytes, and whether a block comment
/// is still open after it; `open` says whether one was before.
fn classify(line: &str, open: bool) -> (Vec<(TokenClass, Range<usize>)>, bool) {
    let (tokens, open) = lex_line(line, open);
    let mut found = Vec::with_capacity(tokens.len());
    for (index, token) in tokens.iter().enumerate() {
        let next = tokens.get(index + 1).map(|t| t.text);
        let class = match token.kind {
            TokenKind::Keyword => TokenClass::Keyword,
            TokenKind::Ident if DECLARATIONS.contains(&token.text) && index == 0 => {
                TokenClass::Keyword
            }
            TokenKind::Ident if next == Some("(") => TokenClass::Function,
            TokenKind::Ident => TokenClass::Identifier,
            TokenKind::Int | TokenKind::Fix => TokenClass::Number,
            TokenKind::Str => TokenClass::String,
            TokenKind::Comment => TokenClass::Comment,
            TokenKind::Punct if "()[]{},;".contains(token.text) => TokenClass::Punctuation,
            TokenKind::Punct => TokenClass::Operator,
            TokenKind::Unknown | TokenKind::End => continue,
        };
        found.push((class, token.span.start as usize..token.span.end as usize));
    }
    (found, open)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes(line: &str, open: u64) -> (Vec<(TokenClass, usize, usize)>, u64) {
        let (tokens, state) = RivetHighlighter.lex_line(line, &LineState::from_raw(open));
        let tokens = tokens.into_iter().map(|t| (t.class, t.start, t.end));
        (tokens.collect(), state.as_raw())
    }

    #[test]
    fn positions_are_in_characters() {
        use TokenClass::*;
        let (found, open) = classes("system é \"ü\" play(1.5) // ö", 0);
        assert_eq!(found[0], (Keyword, 0, 6));
        assert!(found.contains(&(String, 9, 12)));
        assert!(found.contains(&(Function, 13, 17)));
        assert!(found.contains(&(Number, 18, 21)));
        assert_eq!(found.last(), Some(&(Comment, 23, 27)));
        assert_eq!(open, 0);
    }

    #[test]
    fn the_guide_counts_bytes_and_leaves_other_languages_alone() {
        let guide = |lang: &str| {
            let line = "\"ü\" /* ö";
            xui_markdown::Highlighter::line(&RivetHighlighter, lang, line, 0)
        };
        let (spans, open) = guide("rust");
        let found: Vec<_> = spans.into_iter().map(|s| (s.class, s.range)).collect();
        assert_eq!(
            found,
            [(CodeClass::String, 0..4), (CodeClass::Comment, 5..10)]
        );
        assert_eq!(open, 1);
        assert_eq!(guide("text"), (Vec::new(), 0));
    }

    #[test]
    fn block_comments_carry_over() {
        let (_, open) = classes("a /* é", 0);
        assert_eq!(open, 1);
        let (found, open) = classes("é */ let", open);
        assert_eq!(found[0], (TokenClass::Comment, 0, 4));
        assert_eq!(found[1].0, TokenClass::Keyword);
        assert_eq!(open, 0);
    }
}
