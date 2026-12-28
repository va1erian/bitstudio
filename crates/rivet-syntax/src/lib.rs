//! The surface of Rivet: text to tokens to a syntax tree.
//!
//! `docs/language.md` describes the language: code, read by [`parse`], and the
//! small language of sound files, read by [`parse_sounds`]. Parsing never fails
//! as a whole: each returns whatever it understood plus the diagnostics, so tools keep
//! working on a program that is being typed.

pub mod ast;
mod diagnostic;
mod lexer;
mod parser;
mod token;

pub use diagnostic::{Diagnostic, FileLine, LineIndex, Site, Span};
pub use lexer::{lex, lex_line};
pub use parser::{parse, parse_sounds, parse_tests, parse_value};
pub use token::{KEYWORDS, Token, TokenKind};
