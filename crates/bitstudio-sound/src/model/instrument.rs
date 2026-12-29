//! What the sources say about instruments.

use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

use rivet_compiler::settings::{FM, MANNER, OPERATOR, SAMPLE};
use rivet_compiler::{INSTRUMENTS, Source};
use rivet_project::Kind as Project;
use rivet_syntax::ast::Group;

use super::read::Reader;
use super::values::{Switch, Value, string};
use super::{KEYS, LOWEST_KEY, Problems, Recordings};
use crate::text::{Item, Place};

/// The operators of an FM voice.
pub const OPERATORS: usize = 4;

/// The voice of an instrument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

/// The recording of an instrument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recorded {
    /// Its place in the text.
    pub place: Place,
    /// The name of the file.
    pub file: String,
    /// The settings [`SAMPLE`].
    pub settings: [Value; SAMPLE.len()],
    /// Whether a Mega Drive plays it as a drum, beside another recording.
    pub drum: bool,
}

/// An instrument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instrument {
    /// Its name in the program.
    pub name: String,
    /// Whether it came with the language, so that it cannot be changed.
    pub builtin: bool,
    /// The note it has when `notes` name it.
    pub note: Option<String>,
    /// The settings [`MANNER`].
    pub manner: [Value; MANNER.len()],
    /// Its voice; none if it is only a recording, or when the text has a mistake.
    pub fm: Option<Fm>,
    /// Its recording, which a Mega Drive plays only if there is no voice.
    pub recorded: Option<Recorded>,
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
        let recorded = part("sample").map(|(place, part)| Recorded {
            place,
            file: string(part, "file").unwrap_or_default(),
            settings: values.all(part, &SAMPLE),
            drum: values.sounds.drums.contains(&group.name.text),
        });
        Instrument {
            name: group.name.text.clone(),
            builtin,
            note: string(group, "note"),
            manner: values.all(group, &MANNER),
            fm,
            recorded,
            problems: reader.problems(group),
            text: format!("instrument {}", reader.text(group)),
        }
    }
}

/// The instruments that come with the language. They are the same in every project.
pub fn builtin() -> &'static [Arc<Instrument>] {
    static BUILTIN: OnceLock<Vec<Arc<Instrument>>> = OnceLock::new();
    BUILTIN.get_or_init(|| {
        let sources = [Source {
            name: "instruments.snd".into(),
            text: INSTRUMENTS.into(),
        }];
        let sounds = rivet_compiler::sounds(Project::Flat, &sources, &Recordings::default());
        let reader = Reader::new(Project::Flat, &sources, &sounds, &[]);
        let read = |group| Arc::new(Instrument::read(&reader, group, true));
        reader.instruments(0).map(read).collect()
    })
}
