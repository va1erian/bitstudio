//! Tokens to a syntax tree, by recursive descent.

mod arrays;
mod exprs;
mod items;
mod saved;
mod sounds;
mod stmts;
mod testing;

use crate::ast::{Expr, File, Name, SoundFile};
use crate::{Diagnostic, Span, Token, TokenKind, lex};

/// How deeply expressions and blocks may nest, so that hostile input cannot
/// exhaust the stack.
const MAX_DEPTH: u32 = 64;

/// How many levels an expression's tree may have, for the same reason. A chain
/// of operators is as deep as it is long.
const MAX_HEIGHT: u32 = 256;

/// How many patterns a `match` may have, together with those before it in the
/// `match`es around it: every arm and every `|` is one more level of the program
/// that the compiler makes of it, for the same reason. On a 1 MiB stack, debug
/// builds survive about 1300.
const MAX_PATTERNS: u32 = 512;

/// Parses one file of code. The tree holds every declaration that could be
/// understood.
pub fn parse(file: u16, text: &str) -> (File, Vec<Diagnostic>) {
    let mut parser = Parser::new(file, text);
    let file = parser.file();
    (file, parser.problems)
}

/// Parses one file of tests, as [`parse`] does a file of code: it can also have
/// `test "what holds" { .. }`.
pub fn parse_tests(file: u16, text: &str) -> (File, Vec<Diagnostic>) {
    let mut parser = Parser::new(file, text);
    parser.tests = true;
    let file = parser.file();
    (file, parser.problems)
}

/// Parses one sound file, as [`parse`] does a file of code.
pub fn parse_sounds(file: u16, text: &str) -> (SoundFile, Vec<Diagnostic>) {
    let mut parser = Parser::new(file, text);
    let file = parser.sound_file();
    (file, parser.problems)
}

/// Parses `text`, which is nothing but the value of a constant. The error is a
/// sentence for whoever wrote it.
pub fn parse_value(text: &str) -> Result<Expr, String> {
    let mut parser = Parser::new(0, text);
    let value = parser.expr().ok();
    if value.is_some() && parser.peek().kind != TokenKind::End {
        let _ = parser.fail::<()>("one value");
    }
    match (value, parser.problems.into_iter().next()) {
        (Some(value), None) => Ok(value),
        (_, problem) => Err(problem.map_or_else(String::new, |p| p.message)),
    }
}

/// Parsing stopped; the problem is already recorded.
struct Failed;

type Parsed<T> = Result<T, Failed>;

struct Parser<'t> {
    tokens: Vec<Token<'t>>,
    at: usize,
    problems: Vec<Diagnostic>,
    depth: u32,
    /// At least the height of the tree of the expression being parsed.
    height: u32,
    /// The patterns up to here of the `match`es being parsed.
    patterns: u32,
    /// Whether `Name {` starts a struct value here. It does not in the head
    /// of an `if`, `while`, `for` or `match`, where `{` opens the body.
    structs: bool,
    /// Whether this is a file of tests.
    tests: bool,
}

impl<'t> Parser<'t> {
    fn new(file: u16, text: &'t str) -> Parser<'t> {
        let (tokens, problems) = lex(file, text);
        Parser {
            tokens,
            at: 0,
            problems,
            depth: 0,
            height: 0,
            patterns: 0,
            structs: true,
            tests: false,
        }
    }

    fn peek(&self) -> Token<'t> {
        self.tokens[self.at]
    }

    fn peek_second(&self) -> Token<'t> {
        self.tokens[(self.at + 1).min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> Token<'t> {
        let token = self.peek();
        if token.kind != TokenKind::End {
            self.at += 1;
        }
        token
    }

    /// The position of the token before the next one.
    fn last_span(&self) -> Span {
        self.tokens[self.at.saturating_sub(1)].span
    }

    fn at(&self, text: &str) -> bool {
        let token = self.peek();
        token.text == text && token.kind != TokenKind::Str
    }

    fn eat(&mut self, text: &str) -> bool {
        let found = self.at(text);
        if found {
            self.bump();
        }
        found
    }

    fn expect(&mut self, text: &str) -> Parsed<Span> {
        if self.at(text) {
            Ok(self.bump().span)
        } else {
            self.fail(&format!("`{text}`"))
        }
    }

    fn fail<T>(&mut self, wanted: &str) -> Parsed<T> {
        let token = self.peek();
        let found = match token.kind {
            TokenKind::End => "the file ends".to_string(),
            _ => format!("found `{}`", token.text),
        };
        self.report(token.span, format!("expected {wanted}, but {found}"));
        Err(Failed)
    }

    fn report(&mut self, span: Span, message: String) {
        self.problems.push(Diagnostic::new(span, message));
    }

    fn name(&mut self, wanted: &str) -> Parsed<Name> {
        let token = self.peek();
        if token.kind != TokenKind::Ident {
            return self.fail(wanted);
        }
        self.bump();
        Ok(Name {
            text: token.text.into(),
            span: token.span,
        })
    }

    fn string(&mut self, wanted: &str) -> Parsed<Name> {
        let token = self.peek();
        if token.kind != TokenKind::Str {
            return self.fail(wanted);
        }
        self.bump();
        Ok(Name {
            text: token.text.trim_matches('"').into(),
            span: token.span,
        })
    }

    /// Parses `item, item, ..` up to `close`, which is consumed.
    fn list<T>(
        &mut self,
        close: &str,
        mut item: impl FnMut(&mut Self) -> Parsed<T>,
    ) -> Parsed<Vec<T>> {
        let mut items = Vec::new();
        while !self.eat(close) {
            items.push(item(self)?);
            if !self.eat(",") {
                self.expect(close)?;
                break;
            }
        }
        Ok(items)
    }

    /// Runs `parse` one nesting level deeper.
    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Parsed<T>) -> Parsed<T> {
        if self.depth == MAX_DEPTH {
            let span = self.peek().span;
            self.report(span, "this is nested too deeply".into());
            return Err(Failed);
        }
        self.depth += 1;
        let before = std::mem::take(&mut self.height);
        let result = parse(self);
        self.depth -= 1;
        // What was parsed is one part beside the parts before it.
        self.height = before.max(self.height + 1);
        result
    }

    /// Runs `parse` with struct values allowed or not.
    fn with_structs<T>(&mut self, allowed: bool, parse: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.structs, allowed);
        let result = parse(self);
        self.structs = before;
        result
    }
}

#[cfg(test)]
mod tests;
