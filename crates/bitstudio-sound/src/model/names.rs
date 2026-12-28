//! Names that are still free, and the sources a book was read from.

use std::collections::BTreeSet;

use rivet_compiler::Source;
use rivet_syntax::{Token, TokenKind, lex};

use super::{Book, builtin};
use crate::text::{Item, Place, block, declaration};

impl Book {
    /// The text of `file`.
    pub fn text(&self, file: &str) -> Option<&str> {
        let source = self.sources.iter().find(|source| source.name == file)?;
        Some(&source.text)
    }

    /// What the sources say when `file` has another text. Only the recordings are
    /// there that there were before.
    pub fn with(&self, file: &str, text: &str) -> Book {
        let mut sources = self.sources.to_vec();
        match sources.iter_mut().find(|source| source.name == file) {
            Some(source) => text.clone_into(&mut source.text),
            None => sources.push(Source {
                name: file.to_owned(),
                text: text.to_owned(),
            }),
        }
        Book::read(self.project, &sources, &self.recordings)
    }

    /// The text of a declaration, with its comments.
    pub fn declaration(&self, item: &Item) -> Option<String> {
        let mut sources = self.sources.iter();
        sources.find_map(|source| declaration(&source.text, item))
    }

    /// The text of a block, with its comments.
    pub fn block(&self, place: &Place) -> Option<String> {
        let mut sources = self.sources.iter();
        sources.find_map(|source| block(&source.text, place))
    }

    /// `base`, or if the sources use that word already, the first of `base_2`,
    /// `base_3` and so on that they do not.
    pub fn free_name(&self, base: &str) -> String {
        let used = self.words();
        let base = match base.rsplit_once('_') {
            Some((start, end)) if !start.is_empty() && end.parse::<u32>().is_ok() => start,
            _ => base,
        };
        let numbered = (2_u32..).map(|number| format!("{base}_{number}"));
        let mut names = std::iter::once(base.to_owned()).chain(numbered);
        let free = names.find(|name| !used.contains(name.as_str()));
        free.unwrap_or_default()
    }

    /// Whether the project can have something new called `name`, or why not.
    pub fn can_name(&self, name: &str) -> Result<(), String> {
        let (tokens, _) = lex(0, name);
        let whole = |t: &Token<'_>| t.kind == TokenKind::Ident && t.text == name;
        if !tokens.first().is_some_and(whole) {
            return Err(format!("`{name}` cannot be a name"));
        }
        let known = builtin().iter().any(|instrument| instrument.name == name);
        if known || self.words().contains(name) {
            return Err(format!("`{name}` is the name of something else"));
        }
        Ok(())
    }

    /// Every name in the sources, also those within functions.
    fn words(&self) -> BTreeSet<&str> {
        let tokens = self
            .sources
            .iter()
            .flat_map(|source| lex(0, &source.text).0);
        let names = tokens.filter(|token| token.kind == TokenKind::Ident);
        names.map(|token| token.text).collect()
    }
}
