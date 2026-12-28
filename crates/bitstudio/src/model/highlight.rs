//! Rivet tokens as the classes an editor colours: those of code and those of
//! sound files.

use rivet_syntax::{TokenKind, lex_line};
use std::ops::Range;
use xui_code_editor::{Highlighter, LineState, Token, TokenClass};
use xui_markdown::{CodeClass, CodeSpan};

/// Words that begin declarations of code. The compiler does not reserve them.
pub const DECLARATIONS: [&str; 3] = ["struct", "system", "on"];

/// The words of sound files: those that begin declarations and blocks.
pub const SOUND_WORDS: [&str; 7] = [
    "sound",
    "music",
    "instrument",
    "track",
    "fm",
    "operator",
    "sample",
];

/// Highlights Rivet code one line at a time.
#[derive(Clone, Copy, Debug, Default)]
pub struct RivetHighlighter;

/// Highlights a sound file one line at a time.
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundHighlighter;

impl Highlighter for RivetHighlighter {
    fn lex_line(&self, line: &str, state: &LineState) -> (Vec<Token>, LineState) {
        in_characters(line, state, false)
    }
}

impl Highlighter for SoundHighlighter {
    fn lex_line(&self, line: &str, state: &LineState) -> (Vec<Token>, LineState) {
        in_characters(line, state, true)
    }
}

fn in_characters(line: &str, state: &LineState, sounds: bool) -> (Vec<Token>, LineState) {
    let (tokens, open) = classify(line, state.as_raw() != 0, sounds);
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

/// Colours the programs in the guide like the code editor's.
impl xui_markdown::Highlighter for RivetHighlighter {
    fn line(&self, lang: &str, line: &str, state: u32) -> (Vec<CodeSpan>, u32) {
        // Rivet code is marked as Rust, which is what GitHub knows how to colour,
        // and a sound file as `snd`.
        if lang != "rust" && lang != "snd" {
            return (Vec::new(), 0);
        }
        let (tokens, open) = classify(line, state != 0, lang == "snd");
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
fn classify(line: &str, open: bool, sounds: bool) -> (Vec<(TokenClass, Range<usize>)>, bool) {
    let (tokens, open) = lex_line(line, open);
    let mut found = Vec::with_capacity(tokens.len());
    for (index, token) in tokens.iter().enumerate() {
        let next = tokens.get(index + 1).map(|t| t.text);
        let class = match token.kind {
            TokenKind::Keyword => TokenClass::Keyword,
            // `sound:` is a setting that is misspelled, not the word.
            TokenKind::Ident
                if sounds && SOUND_WORDS.contains(&token.text) && next != Some(":") =>
            {
                TokenClass::Keyword
            }
            TokenKind::Ident if !sounds && DECLARATIONS.contains(&token.text) && index == 0 => {
                TokenClass::Keyword
            }
            // A test has a name in quotes; anything else called so is a name like others.
            TokenKind::Ident if !sounds && index == 0 && is_test(&tokens) => TokenClass::Keyword,
            TokenKind::Punct if token.text == "@" => TokenClass::Keyword,
            TokenKind::Ident if index > 0 && tokens[index - 1].text == "@" => TokenClass::Keyword,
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

/// Whether a line begins a test: `test "what holds" {`.
fn is_test(tokens: &[rivet_syntax::Token<'_>]) -> bool {
    matches!(tokens, [word, name, ..] if word.text == "test" && name.kind == TokenKind::Str)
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
    fn a_test_is_known_by_its_name() {
        let first = |line| classes(line, 0).0[0];
        assert_eq!(first("test \"a\" {"), (TokenClass::Keyword, 0, 4));
        assert_eq!(first("test = 1;"), (TokenClass::Identifier, 0, 4));
    }

    #[test]
    fn annotations_are_like_keywords() {
        use TokenClass::*;
        let (found, _) = classes("@place(near) fn place(", 0);
        assert_eq!(found[..2], [(Keyword, 0, 1), (Keyword, 1, 6)]);
        assert!(found.contains(&(Identifier, 7, 11)));
        assert!(found.contains(&(Function, 16, 21)));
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
    fn sound_files_have_words_of_their_own() {
        use TokenClass::*;
        let line = "music M { track { notes: \"C4\" } }";
        let (found, _) = SoundHighlighter.lex_line(line, &LineState::from_raw(0));
        let keywords = found.iter().filter(|t| t.class == Keyword);
        let keywords: Vec<usize> = keywords.map(|t| t.start).collect();
        assert_eq!(keywords, [0, 10]);
        let code = classes("music M {", 0).0;
        assert_eq!(code[0].0, Identifier);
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
