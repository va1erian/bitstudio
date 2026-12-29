//! What is placed in a level: the lines `thing KIND X Y name=value ..`. A `.level` of a 3D
//! project has such lines too, with one number more; what is the same is in [`ThingSpec`].
//!
//! What the kinds and their values are is up to the program that uses the map,
//! which declares them; here they are only words.

use std::fmt;

use super::notes::RowNote;
use crate::AssetError;

/// The most things in one map.
pub const MAX_THINGS: usize = 512;

/// The largest x and y of a thing: the far corner of a map of 256 of the largest blocks. Wider
/// maps of such blocks go on without things.
pub const MAX_PLACE: i16 = 16384;

/// The largest [`Map::margin`](super::Map::margin).
pub const MAX_MARGIN: u16 = 256;

/// When a thing is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    /// While its place is near the screen. What the game takes away is gone.
    Near,
    /// While its place is near the screen. What the game takes away is back the
    /// next time its place comes near.
    Again,
    /// As long as the level is open.
    Always,
}

impl Life {
    /// Every life, in the order they are listed.
    pub const ALL: [Life; 3] = [Life::Near, Life::Again, Life::Always];

    /// How it is written.
    pub fn word(self) -> &'static str {
        match self {
            Life::Near => "near",
            Life::Again => "again",
            Life::Always => "always",
        }
    }

    /// The life written as `word`.
    pub fn from_word(word: &str) -> Option<Life> {
        Life::ALL.into_iter().find(|life| life.word() == word)
    }
}

/// What a thing is, whatever the level it is in: the part of its line that is about more
/// than its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThingSpec {
    /// What it is: the name of a function of the program.
    pub kind: String,
    /// When it is there, if not as its kind says.
    pub life: Option<Life>,
    /// Names and values, which are code. Those left out are as its kind says.
    pub values: Vec<(String, String)>,
}

impl ThingSpec {
    /// A thing of `kind`, without values of its own.
    pub fn new(kind: impl Into<String>) -> ThingSpec {
        ThingSpec {
            kind: kind.into(),
            life: None,
            values: Vec::new(),
        }
    }

    /// The value called `name`, if it has one of its own.
    pub fn value(&self, name: &str) -> Option<&str> {
        let found = self.values.iter().find(|(known, _)| known == name);
        found.map(|(_, value)| value.as_str())
    }

    /// Sets the value called `name`, or with `None` leaves it to the kind.
    /// Returns `false` for one that a level's file cannot hold.
    pub fn set_value(&mut self, name: &str, value: Option<&str>) -> bool {
        let value = value.map(str::trim).filter(|value| !value.is_empty());
        if !is_name(name) || value.is_some_and(|value| !is_value(value)) {
            return false;
        }
        let at = self.values.iter().position(|(known, _)| known == name);
        match (at, value) {
            (Some(at), Some(value)) => self.values[at].1 = value.into(),
            (Some(at), None) => drop(self.values.remove(at)),
            (None, Some(value)) => self.values.push((name.into(), value.into())),
            (None, None) => {}
        }
        true
    }

    /// Reads the word before the place of a thing, and those behind it:
    /// `[LIFE] name=value ..`.
    ///
    /// # Errors
    ///
    /// What is wrong with them, without a line.
    pub fn parse(kind: &str, rest: &[&str]) -> Result<ThingSpec, String> {
        if !is_name(kind) {
            return Err(format!("`{}` is not the name of a kind", shown(kind)));
        }
        let mut spec = ThingSpec::new(kind);
        let mut rest = rest;
        if let [word, others @ ..] = rest
            && let Some(life) = Life::from_word(word)
        {
            spec.life = Some(life);
            rest = others;
        }
        for word in rest {
            let pair = word.split_once('=');
            if let Some((name, value)) = pair
                && !is_closed(value)
            {
                let message = "a `\"`, `(` or `)` is without its other half";
                return Err(format!("`{}`: {message}", shown(name)));
            }
            let Some((name, value)) = pair.filter(|(n, v)| is_name(n) && is_value(v)) else {
                return Err(format!(
                    "expected `name=value`, but found `{}`",
                    shown(word)
                ));
            };
            if spec.value(name).is_some() {
                return Err(format!("`{}` is there twice", shown(name)));
            }
            spec.values.push((name.into(), value.into()));
        }
        Ok(spec)
    }

    /// What stands behind the place of a thing, with the space ahead of it.
    pub fn rest(&self) -> String {
        let life = self.life.map(|life| format!(" {}", life.word()));
        let values = self.values.iter();
        let values = values.map(|(name, value)| format!(" {name}={value}"));
        life.into_iter().chain(values).collect()
    }
}

/// Something placed in a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    /// What it is.
    pub spec: ThingSpec,
    /// Pixels from the left of the level.
    pub x: i16,
    /// Pixels from the top of the level.
    pub y: i16,
    /// The comments that stay with its line.
    pub(super) note: RowNote,
}

impl Thing {
    /// A thing of `kind`, without values of its own. Its place is brought into
    /// 0..=[`MAX_PLACE`].
    pub fn new(kind: impl Into<String>, x: i16, y: i16) -> Thing {
        Thing {
            spec: ThingSpec::new(kind),
            x: x.clamp(0, MAX_PLACE),
            y: y.clamp(0, MAX_PLACE),
            note: RowNote::default(),
        }
    }

    /// Another one like it. The comments stay with the line they were written for.
    #[must_use]
    pub fn copy(&self) -> Thing {
        Thing {
            note: RowNote::default(),
            ..self.clone()
        }
    }

    /// Reads `thing KIND X Y [LIFE] name=value ..`.
    pub(super) fn parse(number: usize, line: &str) -> Result<Thing, AssetError> {
        let error = |message: String| AssetError::at_line(number, message);
        let words = words(line);
        let [_, kind, x, y, rest @ ..] = words.as_slice() else {
            return Err(error("expected `thing KIND X Y`".into()));
        };
        let spec = ThingSpec::parse(kind, rest).map_err(error)?;
        let place = |word: &str| {
            let place = word.parse().ok();
            place.filter(|place| (0..=MAX_PLACE).contains(place))
        };
        let (Some(x), Some(y)) = (place(x), place(y)) else {
            return Err(error(format!(
                "a place goes from 0 to {MAX_PLACE}, in pixels"
            )));
        };
        let note = RowNote::default();
        Ok(Thing { spec, x, y, note })
    }
}

impl fmt::Display for Thing {
    /// The line of the file, without its comment.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Thing { spec, x, y, .. } = self;
        write!(f, "thing {} {x} {y}{}", spec.kind, spec.rest())
    }
}

/// Reads `margin PIXELS`.
pub(super) fn parse_margin(number: usize, line: &str) -> Result<u16, AssetError> {
    let words = words(line);
    let margin = match words.as_slice() {
        [_, margin] => margin.parse().ok().filter(|&n| n <= MAX_MARGIN),
        _ => None,
    };
    margin.ok_or_else(|| {
        let message = format!("expected `margin PIXELS`, from 0 to {MAX_MARGIN}");
        AssetError::at_line(number, message)
    })
}

/// Follows the texts and parentheses of a line, a character at a time.
#[derive(Clone, Copy, Default)]
struct Inside {
    text: bool,
    parentheses: usize,
}

impl Inside {
    /// Goes past `c`. Returns `false` for a `)` that closes nothing.
    fn pass(&mut self, c: char) -> bool {
        match c {
            '"' => self.text = !self.text,
            '(' if !self.text => self.parentheses += 1,
            ')' if !self.text => match self.parentheses.checked_sub(1) {
                Some(left) => self.parentheses = left,
                None => return false,
            },
            _ => {}
        }
        true
    }

    /// Whether everything is closed.
    fn is_over(self) -> bool {
        !self.text && self.parentheses == 0
    }
}

/// The words of a line. Space inside a `"text"` or parentheses parts none.
pub fn words(line: &str) -> Vec<&str> {
    let mut inside = Inside::default();
    let words = line.split(move |c: char| {
        inside.pass(c);
        c.is_whitespace() && inside.is_over()
    });
    words.filter(|word| !word.is_empty()).collect()
}

fn is_name(word: &str) -> bool {
    let letter = |c: char| c.is_ascii_alphabetic() || c == '_';
    word.starts_with(letter) && word.chars().all(|c| letter(c) || c.is_ascii_digit())
}

/// Whether a value is one word of a line, with everything in it closed.
fn is_value(value: &str) -> bool {
    let (content, comment) = super::split_comment(value);
    let whole = content == value && comment.is_empty() && words(value) == [value];
    whole && is_closed(value) && !value.chars().any(char::is_control)
}

/// Whether every text and parenthesis has its two halves.
fn is_closed(value: &str) -> bool {
    let mut inside = Inside::default();
    value.chars().all(|c| inside.pass(c)) && inside.is_over()
}

/// A word as messages quote it.
fn shown(word: &str) -> String {
    word.chars().take(20).collect()
}
