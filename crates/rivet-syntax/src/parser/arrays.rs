//! What stands in `[ ]`: the elements of an array, a formula for them, or a value for each
//! name of an enum.

use super::{Failed, Parsed, Parser};
use crate::ast::{Computed, Entry, ExprKind};
use crate::{Diagnostic, TokenKind};

impl Parser<'_> {
    pub(super) fn array(&mut self) -> Parsed<ExprKind> {
        self.expect("[")?;
        if self.eat("]") {
            return Ok(ExprKind::Array(Vec::new()));
        }
        if self.at("for") {
            return self.computed();
        }
        if self.at_entry() {
            return Ok(ExprKind::Table(self.list("]", Self::table_entry)?));
        }
        let first = self.inner()?;
        if self.at(":")
            && let ExprKind::Path(owner, member) = &first.kind
        {
            let message = format!("a table's names stand without `{}::`", owner.text);
            let help = format!("write `{}: ..`", member.text);
            self.problems
                .push(Diagnostic::new(first.span, message).help(help));
            return Err(Failed);
        }
        if self.eat(";") {
            let count = self.inner()?;
            self.expect("]")?;
            return Ok(ExprKind::Repeat(Box::new(first), Box::new(count)));
        }
        let mut values = vec![first];
        if self.eat(",") {
            values.extend(self.list("]", Self::inner)?);
        } else {
            self.expect("]")?;
        }
        Ok(ExprKind::Array(values))
    }

    /// `for name in from..to { element }]`, after the `[`.
    fn computed(&mut self) -> Parsed<ExprKind> {
        self.bump();
        let name = self.name("the name of the index")?;
        self.expect("in")?;
        let from = self.head()?;
        let inclusive = self.eat("..=");
        if !inclusive && !self.eat("..") {
            let help = "a computed array counts a range: `[for i in 0..4 { .. }]`";
            let span = self.peek().span;
            self.problems
                .push(Diagnostic::new(span, "expected `..`").help(help));
            return Err(Failed);
        }
        let to = self.head()?;
        let problems = self.problems.len();
        let body = self.block()?;
        self.expect("]")?;
        // What was refused in the block is not also missing from it.
        if self.problems.len() != problems {
            return Ok(ExprKind::Broken);
        }
        Ok(ExprKind::Computed(Box::new(Computed {
            name,
            from,
            to,
            inclusive,
            body,
        })))
    }

    /// Whether `Name:`, `Name | Name:` or `_:` comes next. `A | B` alone is a number.
    fn at_entry(&self) -> bool {
        let mut rest = self.tokens[self.at..].iter();
        loop {
            if !matches!(rest.next(), Some(token) if token.kind == TokenKind::Ident) {
                return false;
            }
            match rest.next().map(|token| token.text) {
                Some(":") => return true,
                Some("|") => {}
                _ => return false,
            }
        }
    }

    fn table_entry(&mut self) -> Parsed<Entry> {
        let first = self.peek().span;
        let mut names = Vec::new();
        if !self.eat("_") {
            names.push(self.name("a name and its value")?);
            while self.eat("|") {
                names.push(self.name("a name")?);
            }
        }
        let span = first.to(self.last_span());
        self.expect(":")?;
        let value = self.inner()?;
        Ok(Entry { names, value, span })
    }
}
