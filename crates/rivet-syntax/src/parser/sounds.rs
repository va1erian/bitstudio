//! The language of sound files: `sound`, `music` and `instrument`
//! declarations, which an editor draws.

use super::items::nesting;
use super::{Failed, Parsed, Parser};
use crate::TokenKind;
use crate::ast::{Expr, Group, Setting, SoundFile, SoundItem};

/// The words that begin a declaration of a sound file.
pub(super) const WORDS: [&str; 3] = ["sound", "music", "instrument"];

impl Parser<'_> {
    pub(super) fn sound_file(&mut self) -> SoundFile {
        let mut file = SoundFile::default();
        while self.peek().kind != TokenKind::End {
            let before = self.at;
            match self.sound_item() {
                Ok(item) => file.items.push(item),
                Err(Failed) => self.skip_sound_item(before),
            }
        }
        file
    }

    /// Skips to the next declaration of a sound file.
    fn skip_sound_item(&mut self, started_at: usize) {
        self.at = self.at.max(started_at + 1).min(self.tokens.len() - 1);
        self.depth = 0;
        let mut braces = 0;
        for token in &self.tokens[started_at..self.at] {
            braces = nesting(braces, token.text);
        }
        while self.peek().kind != TokenKind::End && !self.starts_sound_item(braces == 0) {
            braces = nesting(braces, self.bump().text);
        }
    }

    /// Whether a declaration of a sound file seems to begin here. Code that does
    /// not belong has braces of its own, so it must be outside them, unless a
    /// brace was forgotten before.
    fn starts_sound_item(&self, outside: bool) -> bool {
        let after_end = self.at == 0 || matches!(self.tokens[self.at - 1].text, "}" | ";");
        let named = self.peek_second().kind == TokenKind::Ident;
        WORDS.contains(&self.peek().text) && named && (outside || after_end)
    }

    fn sound_item(&mut self) -> Parsed<SoundItem> {
        let first = self.peek();
        if first.kind == TokenKind::Str || !WORDS.contains(&first.text) {
            let message = "a sound file holds only `sound`, `music` and `instrument`; \
                code belongs in a `.rv` file";
            self.report(first.span, message.into());
            return Err(Failed);
        }
        self.bump();
        match first.text {
            "sound" => {
                let name = self.name("the sound's name")?;
                self.expect("{")?;
                let settings = self.list("}", Self::setting)?;
                Ok(SoundItem::Sound(Group {
                    span: name.span.to(self.last_span()),
                    name,
                    settings,
                    groups: Vec::new(),
                }))
            }
            "instrument" => {
                let name = self.name("the instrument's name")?;
                self.group(name).map(SoundItem::Instrument)
            }
            _ => {
                let name = self.name("the music's name")?;
                self.group(name).map(SoundItem::Music)
            }
        }
    }

    fn setting(&mut self) -> Parsed<Setting> {
        let key = self.name("a setting such as `volume` or `notes`")?;
        self.expect(":")?;
        let value: Expr = self.expr()?;
        Ok(Setting { key, value })
    }

    /// The settings and blocks of `name { key: value, block { .. } .. }`.
    fn group(&mut self, name: crate::ast::Name) -> Parsed<Group> {
        self.expect("{")?;
        let mut settings = Vec::new();
        let mut groups = Vec::new();
        while !self.eat("}") {
            if self.at_group() {
                let name = self.name("a block such as `track`")?;
                groups.push(self.nested(|p| p.group(name))?);
                self.eat(",");
            } else {
                settings.push(self.setting()?);
                if !self.eat(",") && !self.at("}") && !self.at_group() {
                    return self.fail("`,` or `}`");
                }
            }
        }
        Ok(Group {
            span: name.span.to(self.last_span()),
            name,
            settings,
            groups,
        })
    }

    fn at_group(&self) -> bool {
        self.peek().kind == TokenKind::Ident && self.peek_second().text == "{"
    }
}
