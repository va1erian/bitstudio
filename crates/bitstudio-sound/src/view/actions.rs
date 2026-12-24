//! What the buttons change in the text.

use super::list::Entry;
use super::msg::{Action, Struck, TrackAction};
use crate::model::{Book, Kind};
use crate::text::{Edit, Item};

/// The voice of a new instrument: something plain that is heard.
const FM: &str = "fm {
        algorithm: 4, feedback: 3,
        operator { decay: 10, sustain: 3, level: 30, multiple: 2 }
        operator { decay: 8, sustain: 2, level: 8 }
        operator { decay: 10, sustain: 3, level: 36 }
        operator { decay: 8, sustain: 2, level: 14 }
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

/// What `action` does while `chosen` is shown.
pub(super) fn act(book: &Book, chosen: Option<&Entry>, action: Action) -> Outcome {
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
            let text = format!("instrument {name} {{\n    {FM}\n}}");
            Outcome::declare(after, Item::Instrument(name), text)
        }
        Action::Copy => chosen.map_or_else(Outcome::default, |entry| copy(book, entry)),
        Action::Delete => after.map_or_else(Outcome::default, |item| {
            Outcome::of(vec![Edit::Delete(item)])
        }),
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
