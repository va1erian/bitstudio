//! What the sources say about instruments.

use std::sync::{Arc, OnceLock};

use rivet_compiler::settings::{ENVELOPE, FM, MANNER, OPERATOR, SWEEP};
use rivet_compiler::{INSTRUMENTS, Source};
use rivet_syntax::ast::Group;

use super::read::Reader;
use super::values::{Switch, Value, string};
use super::{KEYS, LOWEST_KEY, Problems};
use crate::text::{Item, Place};

/// The operators of an FM voice.
pub const OPERATORS: usize = 4;

/// The part that the Mega Drive plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fm {
    /// Its place in the text.
    pub place: Place,
    /// Whether it is noise, which has no other settings.
    pub noise: Switch,
    /// The settings [`FM`].
    pub settings: [Value; FM.len()],
    /// The settings [`OPERATOR`] of each; not four when the text has a mistake.
    pub operators: Vec<[Value; OPERATOR.len()]>,
}

/// The part that the PC and the Super Nintendo play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wave {
    /// Its place in the text.
    pub place: Place,
    /// Whether it is noise, which only has an envelope.
    pub noise: Switch,
    /// The settings [`ENVELOPE`].
    pub envelope: [Value; ENVELOPE.len()],
    /// The settings [`SWEEP`].
    pub sweep: [Value; SWEEP.len()],
    /// The levels of the harmonics of each wave.
    pub waves: Vec<Vec<u8>>,
}

/// An instrument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instrument {
    /// Its name in the program.
    pub name: String,
    /// Whether it came with the language, so that it cannot be changed.
    pub builtin: bool,
    /// The note it has when `notes` name it.
    pub note: Option<String>,
    /// The settings [`MANNER`].
    pub manner: [Value; MANNER.len()],
    /// Its part for the Mega Drive.
    pub fm: Option<Fm>,
    /// Its part for the PC and the Super Nintendo.
    pub wave: Option<Wave>,
    /// What is wrong with its text.
    pub problems: Problems,
    /// Its declaration, with numbers in place of expressions.
    pub(super) text: String,
}

impl Instrument {
    /// Where its own settings are.
    pub fn place(&self) -> Place {
        Place::of(Item::Instrument(self.name.clone()))
    }

    /// The key it has when `notes` name it, or else middle C.
    pub fn key(&self) -> u8 {
        let pitch = self.note.as_deref().and_then(rivet_compiler::pitch);
        let key = pitch.and_then(|pitch| ((pitch / 16) as u8).checked_sub(LOWEST_KEY));
        key.filter(|key| *key < KEYS).unwrap_or(60 - LOWEST_KEY)
    }

    /// Its declaration, under the name `name`.
    pub fn copy(&self, name: &str) -> String {
        let head = format!("instrument {}", self.name);
        let rest = self.text.strip_prefix(&head).unwrap_or_default();
        format!("instrument {name}{rest}")
    }

    pub(super) fn read(reader: &Reader<'_>, group: &Group, builtin: bool) -> Instrument {
        let values = &reader.values;
        let place = Place::of(Item::Instrument(group.name.text.clone()));
        let part = |name: &str| {
            let mut parts = group.groups.iter().enumerate();
            let (at, part) = parts.find(|(_, part)| part.name.text == name)?;
            Some((place.block(at), part))
        };
        let fm = part("fm").map(|(place, part)| Fm {
            place,
            noise: values.switch(part, "noise"),
            settings: values.all(part, &FM),
            operators: part
                .groups
                .iter()
                .map(|o| values.all(o, &OPERATOR))
                .collect(),
        });
        let wave = part("wave").map(|(place, part)| Wave {
            place,
            noise: values.switch(part, "noise"),
            envelope: values.all(part, &ENVELOPE),
            sweep: values.all(part, &SWEEP),
            waves: waves(&string(part, "waves").unwrap_or_default()),
        });
        Instrument {
            name: group.name.text.clone(),
            builtin,
            note: string(group, "note"),
            manner: values.all(group, &MANNER),
            fm,
            wave,
            problems: reader.problems(group),
            text: format!("instrument {}", reader.text(group)),
        }
    }
}

/// The instruments that come with the language.
pub fn builtin() -> &'static [Arc<Instrument>] {
    static BUILTIN: OnceLock<Vec<Arc<Instrument>>> = OnceLock::new();
    BUILTIN.get_or_init(|| {
        let sources = [Source {
            name: "instruments.rv".into(),
            text: INSTRUMENTS.into(),
        }];
        let sounds = rivet_compiler::sounds(&sources);
        let reader = Reader::new(&sources, &sounds, &[]);
        let read = |group| Arc::new(Instrument::read(&reader, group, true));
        reader.instruments(0).map(read).collect()
    })
}

/// The levels in the text of `waves`. A word that is no level counts as 0; the
/// compiler has reported it.
fn waves(text: &str) -> Vec<Vec<u8>> {
    let level = |word: &str| word.parse().unwrap_or(0);
    let wave = |wave: &str| wave.split_whitespace().map(level).collect();
    text.split('|').map(wave).collect()
}

/// The text of `waves`.
pub fn waves_text(waves: &[Vec<u8>]) -> String {
    let wave = |wave: &Vec<u8>| {
        let words: Vec<String> = wave.iter().map(u8::to_string).collect();
        words.join(" ")
    };
    let waves: Vec<String> = waves.iter().map(wave).collect();
    waves.join(" | ")
}
