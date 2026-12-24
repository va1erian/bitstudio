//! What the buttons change in the text.

use rivet_mir::instruments::MAX_LEVEL;

use super::list::Entry;
use super::msg::{Action, Part, Struck, TrackAction};
use super::waves;
use crate::model::{Book, Instrument, Kind, Wave};
use crate::text::{Edit, Item, Place};

/// What a new part of an instrument is: something plain that is heard.
const FM: &str = "fm {
        algorithm: 4, feedback: 3,
        operator { decay: 10, sustain: 3, level: 30, multiple: 2 }
        operator { decay: 8, sustain: 2, level: 8 }
        operator { decay: 10, sustain: 3, level: 36 }
        operator { decay: 8, sustain: 2, level: 14 }
    }";
const WAVE: &str = "wave {
        decay: 3, sustain: 5,
        waves: \"99 50 33 25 20 17 14 12\",
    }";

/// What a button does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The changes to the text.
    pub edits: Vec<Edit>,
    /// What is to be chosen once they are made.
    pub choose: Option<Item>,
    /// A note to hear then.
    pub note: Option<Struck>,
    /// The wave to show then.
    pub(super) wave: Option<usize>,
    /// What has become of the tracks.
    pub(super) track: Option<TrackAction>,
}

impl Outcome {
    pub(super) fn of(edits: Vec<Edit>) -> Outcome {
        Outcome {
            edits,
            ..Outcome::default()
        }
    }

    fn declare(after: Option<Item>, item: Item, text: String) -> Outcome {
        Outcome {
            edits: vec![Edit::Declare(after, text)],
            choose: Some(item),
            ..Outcome::default()
        }
    }
}

/// What `action` does while `chosen` is shown, with its wave number `wave`.
pub(super) fn act(book: &Book, chosen: Option<&Entry>, wave: usize, action: Action) -> Outcome {
    let after = chosen.and_then(Entry::item);
    match action {
        Action::NewPiece(kind) => {
            let (base, text): (_, fn(&str) -> String) = match kind {
                Kind::Song => ("SONG", |name| {
                    let bar = ["."; 8].join(" ");
                    let bars = [bar.as_str(); 4].join(" | ");
                    format!(
                        "music {name} {{\n    speed: 8,\n    track {{ instrument: lead, notes: \"{bars}\" }}\n}}"
                    )
                }),
                Kind::Effect => ("EFFECT", |name| {
                    format!("sound {name} {{ instrument: lead, notes: \"C5 G5 - .\" }}")
                }),
            };
            let name = book.free_name(base);
            Outcome::declare(after, Item::Piece(name.clone()), text(&name))
        }
        Action::NewInstrument => {
            let name = book.free_name("INSTRUMENT");
            let text = format!("instrument {name} {{\n    {FM}\n    {WAVE}\n}}");
            Outcome::declare(after, Item::Instrument(name), text)
        }
        Action::Copy => chosen.map_or_else(Outcome::default, |entry| copy(book, entry)),
        Action::Delete => after.map_or_else(Outcome::default, |item| {
            Outcome::of(vec![Edit::Delete(item)])
        }),
        Action::Part(_) | Action::Shape(_) | Action::AddWave | Action::RemoveWave => match chosen {
            Some(Entry::Instrument(instrument)) if !instrument.builtin => {
                change(instrument, wave, action)
            }
            _ => Outcome::default(),
        },
        // These need to know what is edited, which the panel of the piece does.
        Action::Track(_) | Action::Notes(_) | Action::Play(_) => Outcome::default(),
    }
}

/// A copy of what is chosen under a name of its own, with its comments.
fn copy(book: &Book, entry: &Entry) -> Outcome {
    let name = book.free_name(&entry.name().to_uppercase());
    let text = match entry.item() {
        Some(item) => book.declaration(&item).and_then(|text| {
            let renamed = Edit::Name(item.clone(), name.clone());
            crate::text::edited(&text, &[renamed])
        }),
        // One that comes with the language has no comments of its own.
        None => match entry {
            Entry::Instrument(instrument) => Some(instrument.copy(&name)),
            Entry::Piece(_) => None,
        },
    };
    let new = match entry {
        Entry::Piece(_) => Item::Piece(name),
        Entry::Instrument(_) => Item::Instrument(name),
    };
    text.map_or_else(Outcome::default, |text| {
        Outcome::declare(entry.item(), new, text)
    })
}

fn change(instrument: &Instrument, at: usize, action: Action) -> Outcome {
    let part = |place: Option<&Place>, text: &str| match place {
        Some(place) => Edit::Remove(place.clone()),
        None => Edit::Add(instrument.place(), text.to_owned()),
    };
    let fm = instrument.fm.as_ref().map(|fm| &fm.place);
    let wave = instrument.wave.as_ref();
    match action {
        Action::Part(Part::Fm) => Outcome::of(vec![part(fm, FM)]),
        Action::Part(Part::Wave) => Outcome::of(vec![part(wave.map(|w| &w.place), WAVE)]),
        _ => wave.map_or_else(Outcome::default, |wave| draw(wave, at, action)),
    }
}

/// Changes the list of waves, of which number `at` is shown.
fn draw(wave: &Wave, at: usize, action: Action) -> Outcome {
    let mut all = wave.waves.clone();
    let shown = all.get(at).cloned().unwrap_or_else(|| vec![MAX_LEVEL]);
    let next = match action {
        Action::Shape(shape) if at < all.len() => {
            all[at] = shape.levels();
            at
        }
        Action::AddWave if all.len() < rivet_compiler::MAX_SWEEP => {
            let next = (at + 1).min(all.len());
            all.insert(next, shown);
            next
        }
        Action::RemoveWave if all.len() > 1 && at < all.len() => {
            all.remove(at);
            at.min(all.len() - 1)
        }
        _ => return Outcome::default(),
    };
    let mut edits = vec![waves::edit(&wave.place, &all)];
    // It cannot be more than there are waves.
    let repeat = &wave.sweep[2];
    let count = all.len() as i16;
    if repeat.number > count {
        edits.push(Edit::number(wave.place.clone(), "repeat", count));
    }
    Outcome {
        edits,
        wave: Some(next),
        ..Outcome::default()
    }
}
