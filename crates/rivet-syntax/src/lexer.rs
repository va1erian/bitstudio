//! Text to tokens.

use crate::token::KEYWORDS;
use crate::{Diagnostic, Span, Token, TokenKind};

/// Operators, longest first.
const PUNCTUATION: &[&str] = &[
    "..=", "<<=", ">>=", "::", "->", "=>", "..", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>",
    "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "+", "-", "*", "/", "%", "&", "|", "^", "!",
    "=", "<", ">", "(", ")", "[", "]", "{", "}", ",", ";", ":", ".", "@",
];

/// Splits a file into tokens, ending with [`TokenKind::End`]. Comments are
/// left out.
pub fn lex(file: u16, text: &str) -> (Vec<Token<'_>>, Vec<Diagnostic>) {
    let mut tokens = Vec::new();
    let mut problems = Vec::new();
    let mut at = 0;
    while let Some(token) = next(file, text, at) {
        at = token.span.end as usize;
        problems.extend(problem(&token));
        if !matches!(token.kind, TokenKind::Comment | TokenKind::Unknown) {
            tokens.push(token);
        }
    }
    let end = text.len() as u32;
    let span = Span {
        file,
        start: end,
        end,
    };
    tokens.push(Token {
        kind: TokenKind::End,
        text: "",
        span,
    });
    (tokens, problems)
}

/// Splits one line into tokens for highlighting. `in_comment` says whether the
/// line begins inside a block comment; the result says whether the next does.
pub fn lex_line(line: &str, in_comment: bool) -> (Vec<Token<'_>>, bool) {
    let mut tokens = Vec::new();
    let mut at = 0;
    if in_comment {
        let end = line.find("*/").map(|i| i + 2);
        at = end.unwrap_or(line.len());
        let span = Span {
            file: 0,
            start: 0,
            end: at as u32,
        };
        tokens.push(Token {
            kind: TokenKind::Comment,
            text: &line[..at],
            span,
        });
        if end.is_none() {
            return (tokens, true);
        }
    }
    while let Some(token) = next(0, line, at) {
        at = token.span.end as usize;
        tokens.push(token);
    }
    let open = tokens
        .last()
        .is_some_and(|t| t.text.starts_with("/*") && !closed_comment(t.text));
    (tokens, open)
}

fn closed_comment(text: &str) -> bool {
    text.len() >= 4 && text.ends_with("*/")
}

fn next(file: u16, text: &str, from: usize) -> Option<Token<'_>> {
    let rest = &text[from..];
    // Some editors mark UTF-8 files with an invisible first character.
    let code = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let start = from + (rest.len() - code.len());
    let rest = code;
    let first = rest.chars().next()?;
    let (kind, len) = if rest.starts_with("//") {
        (TokenKind::Comment, rest.find('\n').unwrap_or(rest.len()))
    } else if let Some(inside) = rest.strip_prefix("/*") {
        (
            TokenKind::Comment,
            inside.find("*/").map_or(rest.len(), |i| i + 4),
        )
    } else if first == '"' {
        (
            TokenKind::Str,
            rest[1..].find('"').map_or(rest.len(), |i| i + 2),
        )
    } else if first.is_ascii_digit() {
        number(rest)
    } else if first.is_ascii_alphabetic() || first == '_' {
        let len = word_len(rest);
        let keyword = KEYWORDS.contains(&&rest[..len]);
        (
            if keyword {
                TokenKind::Keyword
            } else {
                TokenKind::Ident
            },
            len,
        )
    } else if let Some(p) = PUNCTUATION.iter().find(|p| rest.starts_with(**p)) {
        (TokenKind::Punct, p.len())
    } else {
        (TokenKind::Unknown, first.len_utf8())
    };
    let end = start + len;
    let span = Span {
        file,
        start: start as u32,
        end: end as u32,
    };
    Some(Token {
        kind,
        text: &text[start..end],
        span,
    })
}

fn word_len(text: &str) -> usize {
    text.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(text.len())
}

/// A number, together with any letters glued to it, so that `12ab` is one
/// wrong token. `1..3` and `1.abs()` are an integer followed by a dot.
fn number(text: &str) -> (TokenKind, usize) {
    let whole = word_len(text);
    let after = &text[whole..];
    let fraction = after.starts_with('.') && after[1..].starts_with(|c: char| c.is_ascii_digit());
    if fraction {
        (TokenKind::Fix, whole + 1 + word_len(&after[1..]))
    } else {
        (TokenKind::Int, whole)
    }
}

fn problem(token: &Token<'_>) -> Option<Diagnostic> {
    let message = match token.kind {
        TokenKind::Unknown => format!("`{}` has no meaning here", token.text),
        TokenKind::Str if token.text.len() < 2 || !token.text.ends_with('"') => {
            "this string has no closing quote".into()
        }
        TokenKind::Comment if token.text.starts_with("/*") && !closed_comment(token.text) => {
            "this comment is never closed".into()
        }
        _ => return None,
    };
    Some(Diagnostic::new(token.span, message))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str) -> Vec<&str> {
        lex(0, source).0.iter().map(|t| t.text).collect()
    }

    #[test]
    fn numbers_ranges_and_methods_are_told_apart() {
        assert_eq!(
            texts("1.5 0..3 2.abs()"),
            ["1.5", "0", "..", "3", "2", ".", "abs", "(", ")", ""]
        );
        assert_eq!(texts("a<<=1..=b"), ["a", "<<=", "1", "..=", "b", ""]);
    }

    #[test]
    fn problems_have_positions() {
        let (_, problems) = lex(0, "let a = 1 $\n\"open");
        assert_eq!(problems.len(), 2);
        assert_eq!(problems[0].at.span().unwrap().start, 10);
    }

    #[test]
    fn block_comments_span_lines_when_highlighting() {
        let (tokens, open) = lex_line("let /* a", false);
        assert!(open);
        assert_eq!(tokens.len(), 2);
        let (tokens, open) = lex_line("b */ let", true);
        assert!(!open);
        assert_eq!(tokens[1].kind, TokenKind::Keyword);
        assert!(lex_line("/*/", false).1);
    }
}
