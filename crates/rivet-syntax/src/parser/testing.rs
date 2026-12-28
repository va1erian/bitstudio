//! Tests, which only a file of tests has.

use super::{Failed, Parsed, Parser};
use crate::ast::Item;
use crate::{Diagnostic, TokenKind};

impl Parser<'_> {
    /// Whether `test "..."` comes next. `test` alone is a name like any other.
    pub(super) fn at_test(&self) -> bool {
        self.at("test") && self.peek_second().kind == TokenKind::Str
    }

    /// `test "what holds" { .. }`
    pub(super) fn test(&mut self) -> Parsed<Item> {
        let word = self.bump().span;
        if !self.tests {
            let message = "a test cannot be among the sources of the game";
            let help = "write it in a file in the folder `tests`, such as `tests/main.rv`";
            self.problems
                .push(Diagnostic::new(word, message).help(help));
            return Err(Failed);
        }
        let name = self.string("the test's name")?;
        if name.text.trim().is_empty() {
            self.report(name.span, "a test's name says what holds".into());
        }
        Ok(Item::Test(name, self.block()?))
    }
}
