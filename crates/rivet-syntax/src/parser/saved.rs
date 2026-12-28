//! The mark of what a saved game keeps.

use super::{Failed, Parsed, Parser};
use crate::Span;
use crate::ast::{Item, Saved};

/// The annotation's name.
pub(super) const MARK: &str = "saved";

impl Parser<'_> {
    /// `(..) let mut name: type = value;`, behind `@saved`.
    pub(super) fn saved_let(&mut self, span: Span) -> Parsed<Item> {
        let saved = self.saved(span)?;
        self.expect("let")?;
        let mut variable = self.variable()?;
        variable.saved = Some(saved);
        Ok(Item::Let(variable))
    }

    /// `@saved(..)` before a field, if it has one.
    pub(super) fn saved_field(&mut self) -> Parsed<Option<Saved>> {
        if !self.eat("@") {
            return Ok(None);
        }
        let name = self.name("an annotation's name")?;
        if name.text != MARK {
            let message = format!("a field has no `@{}`, only `@{MARK}`", name.text);
            self.report(name.span, message);
            return Err(Failed);
        }
        self.saved(name.span).map(Some)
    }

    /// `(low..=high)`, `(since 2)`, `(low..=high, since 2)` or nothing, behind the name.
    fn saved(&mut self, span: Span) -> Parsed<Saved> {
        let mut saved = Saved {
            span,
            range: None,
            since: None,
        };
        if !self.eat("(") {
            return Ok(saved);
        }
        if !self.at_since() {
            let low = self.expr()?;
            self.expect("..=")?;
            saved.range = Some(Box::new((low, self.expr()?)));
            if !self.eat(",") {
                self.expect(")")?;
                return Ok(saved);
            }
        }
        if !self.at_since() {
            return self.fail("`since`, and with which layout this came");
        }
        self.bump();
        saved.since = Some(Box::new(self.expr()?));
        self.expect(")")?;
        Ok(saved)
    }

    fn at_since(&self) -> bool {
        self.at("since") && self.peek_second().text != "..="
    }
}
