//! From sources to a [`Book`].

use std::sync::Arc;

use rivet_compiler::settings::{LAYER, MANNER, PRIORITY, SPEED, VOLUME};
use rivet_compiler::{DEFAULT_INSTRUMENT, Files, SOUND_SPEED, Sounds, Source};
use rivet_project::Kind as Project;
use rivet_syntax::Span;
use rivet_syntax::ast::{ExprKind, Group, SoundItem};

use super::instrument::{Instrument, builtin};
use super::recordings::Keeper;
use super::values::{Value, Values, find, string};
use super::{Book, Kind, Piece, Problems, Step, Track};

impl Book {
    /// Reads the songs, effects and instruments of the `sources` of a `project` of some
    /// kind. Mistakes elsewhere in the program do not matter. The recordings come from
    /// `files`.
    pub fn read(project: Project, sources: &[Source], files: &dyn Files) -> Book {
        let keeper = Keeper::new(files);
        let sounds = rivet_compiler::sounds(project, sources, &keeper);
        let reader = Reader::new(project, sources, &sounds, &[]);
        let mut book = Book {
            project,
            sources: sources.into(),
            recordings: keeper.kept(),
            usage: sounds.usage,
            ..Book::default()
        };
        for (number, source) in sources.iter().enumerate() {
            let read = |group| Arc::new(Instrument::read(&reader, group, false));
            let found: Vec<_> = reader.instruments(number).map(read).collect();
            book.instruments.insert(source.name.clone(), found);
        }
        let own: Vec<Arc<Instrument>> = book.instruments.values().flatten().cloned().collect();
        let reader = Reader::new(project, sources, &sounds, &own);
        for (source, file) in sources.iter().zip(&sounds.files) {
            let mut pieces = Vec::new();
            for item in &file.items {
                match item {
                    SoundItem::Music(group) => pieces.push(reader.piece(group, Kind::Song)),
                    SoundItem::Sound(group) => pieces.push(reader.piece(group, Kind::Effect)),
                    SoundItem::Instrument(_) => {}
                }
            }
            pieces.sort_by_key(|piece| piece.kind == Kind::Effect);
            let pieces = pieces.into_iter().map(Arc::new).collect();
            book.pieces.insert(source.name.clone(), pieces);
        }
        book
    }
}

pub(super) struct Reader<'a> {
    project: Project,
    pub values: Values<'a>,
    sounds: &'a Sounds,
    /// The project's own instruments, once they are known.
    own: &'a [Arc<Instrument>],
}

impl<'a> Reader<'a> {
    pub fn new(
        project: Project,
        sources: &'a [Source],
        sounds: &'a Sounds,
        own: &'a [Arc<Instrument>],
    ) -> Self {
        Reader {
            project,
            values: Values {
                texts: sources,
                sounds,
            },
            sounds,
            own,
        }
    }

    /// The instruments declared in a file.
    pub fn instruments(&self, file: usize) -> impl Iterator<Item = &'a Group> + use<'a> {
        self.sounds.files[file]
            .items
            .iter()
            .filter_map(|item| match item {
                SoundItem::Instrument(group) => Some(group),
                _ => None,
            })
    }

    fn piece(&self, group: &Group, kind: Kind) -> Piece {
        let song = self.values.or(group, &SPEED, SPEED.default);
        let (word, tracks) = match kind {
            Kind::Song => {
                let track = |track| self.track(track, song.number);
                ("music", group.groups.iter().map(track).collect())
            }
            Kind::Effect => ("sound", vec![self.track(group, SOUND_SPEED)]),
        };
        Piece {
            name: group.name.text.clone(),
            kind,
            speed: song,
            priority: self.values.or(group, &PRIORITY, PRIORITY.default),
            tracks,
            problems: self.problems(group),
            text: format!("{word} {}", self.text(group)),
        }
    }

    fn track(&self, group: &Group, speed: i16) -> Track {
        let notes = string(group, "notes").unwrap_or_default();
        let (steps, bars) = steps(&notes);
        let (instrument, named) = match find(group, "instrument").map(|s| &s.value.kind) {
            Some(ExprKind::Name(name)) => (Some(name.clone()), true),
            _ if steps.iter().any(|s| matches!(s, Step::Note(_))) => {
                (Some(DEFAULT_INSTRUMENT.to_owned()), false)
            }
            _ => (None, false),
        };
        let manner = self.manner(instrument.as_deref());
        let or = |field, otherwise| self.values.or(group, field, otherwise);
        let speed = or(&SPEED, speed);
        Track {
            instrument,
            named,
            // One with a mistake has the number of the song, so it is never 0.
            speed: speed.number.unsigned_abs().max(1).into(),
            settings: [
                or(&VOLUME, VOLUME.default),
                speed,
                or(&MANNER[0], manner[0]),
                or(&MANNER[1], manner[1]),
                or(&MANNER[2], manner[2]),
                or(&LAYER, LAYER.default),
            ],
            notes,
            steps,
            bars,
        }
    }

    /// The `decay`, `slide` and `vibrato` that an instrument has of its own.
    fn manner(&self, name: Option<&str>) -> [i16; 3] {
        let mut known = self.own.iter().chain(builtin());
        let found = name.and_then(|name| known.find(|i| i.name == name));
        let numbers = |i: &Arc<Instrument>| i.manner.each_ref().map(|value: &Value| value.number);
        found.map(numbers).unwrap_or_default()
    }

    /// What is wrong within `group`.
    pub fn problems(&self, group: &Group) -> Problems {
        let inside = (self.sounds.problems.iter())
            .filter(|(_, p)| p.at.span().is_some_and(|at| within(at, group.span)));
        Problems {
            project: self.project,
            found: inside.map(|(t, p)| (*t, p.message.clone())).collect(),
        }
    }

    /// The text of `group`, with its settings' literals in place of
    /// expressions: what those name is not in the program that plays it.
    pub fn text(&self, group: &Group) -> String {
        let source = &self.values.texts[usize::from(group.span.file)].text;
        let mut values: Vec<(Span, String)> = (self.sounds.literals.iter())
            .filter(|(span, _)| within(**span, group.span))
            .map(|(span, literal)| (*span, literal.to_string()))
            .collect();
        values.sort_by_key(|(span, _)| span.start);
        let mut text = String::new();
        let mut at = group.span.start;
        for (span, literal) in values {
            text += &source[at as usize..span.start as usize];
            text += &literal;
            at = span.end;
        }
        text + &source[at as usize..group.span.end as usize]
    }
}

fn within(inner: Span, outer: Span) -> bool {
    inner.file == outer.file && inner.start >= outer.start && inner.end <= outer.end
}

/// The steps of `notes`, and which of them begin a bar.
pub(super) fn steps(notes: &str) -> (Vec<Step>, Vec<usize>) {
    let (mut steps, mut bars) = (Vec::new(), Vec::new());
    for bar in notes.split(['|', '\n']) {
        let before = steps.len();
        steps.extend(bar.split_whitespace().map(step));
        if before > 0 && steps.len() > before {
            bars.push(before);
        }
    }
    (steps, bars)
}

fn step(word: &str) -> Step {
    match word {
        "." => Step::Rest,
        "-" => Step::Hold,
        _ => match rivet_compiler::pitch(word) {
            // The compiler counts in sixteenths of a semitone.
            Some(pitch) => Step::Note((pitch / 16) as u8),
            None => Step::Named(word.to_owned()),
        },
    }
}
