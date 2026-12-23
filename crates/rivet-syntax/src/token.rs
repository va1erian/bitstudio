//! Tokens.

use crate::Span;

/// What a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// A name.
    Ident,
    /// A reserved word.
    Keyword,
    /// A whole number, decimal, `0x` or `0b`, with optional `_`.
    Int,
    /// A number with a decimal point.
    Fix,
    /// A `"string"`.
    Str,
    /// Punctuation or an operator.
    Punct,
    /// A `//` or `/* */` comment. The parser never sees these.
    Comment,
    /// Something that is not Rivet.
    Unknown,
    /// The end of the file.
    End,
}

/// A token and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'t> {
    /// What it is.
    pub kind: TokenKind,
    /// Its text.
    pub text: &'t str,
    /// Its position.
    pub span: Span,
}

/// Words that cannot be names. The words that begin a declaration (`sprite`,
/// `system`, ...) are not here: they only mean something between declarations.
pub(crate) const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "despawn", "else", "emit", "enum", "false", "fn", "for",
    "if", "in", "let", "loop", "match", "mut", "none", "return", "spawn", "true", "while",
    "without",
];
