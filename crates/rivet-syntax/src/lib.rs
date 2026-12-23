//! The surface of Rivet: text to tokens to a syntax tree.
//!
//! `docs/language.md` describes the language. Parsing never fails as a whole:
//! [`parse`] returns whatever it understood plus the diagnostics, so tools keep
//! working on a program that is being typed.

pub mod ast;
mod diagnostic;
mod lexer;
mod parser;
mod token;

pub use diagnostic::{Diagnostic, LineIndex, Span};
pub use lexer::{lex, lex_line};
pub use parser::parse;
pub use token::{KEYWORDS, Token, TokenKind};
