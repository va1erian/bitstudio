//! The names a user writes to look at a value, such as `grid[i]`,
//! `target[Pos].x` or `#5`.

use serde::{Deserialize, Serialize};
use std::fmt;

/// The longest text a path is read from.
const MAX_TEXT: usize = 256;
/// The most parts a path may have, nested ones included. It bounds how deep
/// reading, showing and dropping one goes.
const MAX_PARTS: usize = 32;

/// A value of a program, by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Path {
    /// A variable.
    Name(String),
    /// `#5`, the entity in slot 5.
    Slot(u16),
    /// `base.field`
    Field(Box<Path>, String),
    /// `base[index]`: an element, or an entity's component.
    Index(Box<Path>, Box<Subscript>),
}

/// What is written between brackets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Subscript {
    /// An element's number.
    Number(i64),
    /// A variable with the number, or a component's name.
    Path(Path),
}

impl Path {
    /// Reads a path.
    ///
    /// # Errors
    ///
    /// A message for the user when `text` is no path, or one too long.
    pub fn parse(text: &str) -> Result<Path, String> {
        let text = text.trim();
        if text.len() > MAX_TEXT {
            return Err("this is too long".into());
        }
        let mut reader = Reader {
            rest: text,
            parts: 0,
        };
        let path = reader.path()?;
        match reader.rest.trim_start() {
            "" => Ok(path),
            rest => Err(format!("`{rest}` is not expected after `{path}`")),
        }
    }

    pub(super) fn field(self, name: &str) -> Path {
        Path::Field(Box::new(self), name.to_owned())
    }

    pub(super) fn index(self, index: Subscript) -> Path {
        Path::Index(Box::new(self), Box::new(index))
    }

    /// Calls `found` with every variable name the path starts from, those in
    /// brackets too.
    pub(super) fn roots(&self, found: &mut dyn FnMut(&str)) {
        match self {
            Path::Name(name) => found(name),
            Path::Slot(_) => {}
            Path::Field(base, _) => base.roots(found),
            Path::Index(base, index) => {
                base.roots(found);
                if let Subscript::Path(path) = &**index {
                    path.roots(found);
                }
            }
        }
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Path::Name(name) => f.write_str(name),
            Path::Slot(slot) => write!(f, "#{slot}"),
            Path::Field(base, name) => write!(f, "{base}.{name}"),
            Path::Index(base, index) => match &**index {
                Subscript::Number(number) => write!(f, "{base}[{number}]"),
                Subscript::Path(path) => write!(f, "{base}[{path}]"),
            },
        }
    }
}

struct Reader<'a> {
    rest: &'a str,
    parts: usize,
}

impl<'a> Reader<'a> {
    fn eat(&mut self, c: char) -> bool {
        match self.rest.trim_start().strip_prefix(c) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn word(&mut self) -> &'a str {
        let text = self.rest.trim_start();
        let end = text.find(|c: char| !(c.is_alphanumeric() || c == '_'));
        let (word, rest) = text.split_at(end.unwrap_or(text.len()));
        self.rest = rest;
        word
    }

    fn name(&mut self) -> Result<String, String> {
        let word = self.word();
        if word.chars().next().is_some_and(|c| !c.is_numeric()) {
            Ok(word.to_owned())
        } else {
            Err("a name is missing".into())
        }
    }

    fn count(&mut self) -> Result<(), String> {
        self.parts += 1;
        if self.parts > MAX_PARTS {
            return Err("this has too many parts".into());
        }
        Ok(())
    }

    fn path(&mut self) -> Result<Path, String> {
        self.count()?;
        let mut path = if self.eat('#') {
            let number = self.word().parse();
            Path::Slot(number.map_err(|_| "`#` needs an entity's number")?)
        } else {
            Path::Name(self.name()?)
        };
        loop {
            if self.eat('.') {
                self.count()?;
                path = path.field(&self.name()?);
            } else if self.eat('[') {
                self.count()?;
                let index = self.subscript()?;
                if !self.eat(']') {
                    return Err("`]` is missing".into());
                }
                path = path.index(index);
            } else {
                return Ok(path);
            }
        }
    }

    fn subscript(&mut self) -> Result<Subscript, String> {
        let negative = self.eat('-');
        let digits = self
            .rest
            .trim_start()
            .starts_with(|c: char| c.is_ascii_digit());
        if !digits {
            return match negative {
                true => Err("`-` needs a number".into()),
                false => self.path().map(Subscript::Path),
            };
        }
        let word = self.word();
        let number: i64 = word.parse().map_err(|_| format!("`{word}` is no number"))?;
        Ok(Subscript::Number(if negative { -number } else { number }))
    }
}
