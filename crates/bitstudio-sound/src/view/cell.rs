//! One setting of a row of them: its value, and the changes that give it another.

use rivet_compiler::MAX_STEPS;
use rivet_compiler::settings::{Field, SPEED};

use crate::model::{KEYS, LOWEST_KEY, Origin, Switch, Value, word};
use crate::text::{Edit, Notes, Place};

/// How a number is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Number,
    /// The `speed` of a song, with what musicians call it beside it.
    Tempo,
    /// How many steps these notes are.
    Steps(Box<Notes>),
    /// `"C2"`, for a MIDI number.
    Pitch,
    /// On or off, and the changes that lead to each: some of the other settings
    /// only exist with one of them.
    Switch([Vec<Edit>; 2]),
}

/// A setting that can be changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Cell {
    pub kind: Kind,
    pub field: Field,
    pub value: Value,
    /// Where it is in the text.
    place: Option<Place>,
}

/// The beats per minute of a song whose steps last `speed` frames, if a beat has
/// four steps, as in most.
fn beats(speed: i16) -> i16 {
    let speed = speed.max(1);
    (60 * 60 / 4 + speed / 2) / speed
}

impl Cell {
    pub fn number(place: &Place, field: Field, value: &Value) -> Cell {
        Cell {
            kind: Kind::Number,
            field,
            value: value.clone(),
            place: Some(place.clone()),
        }
    }

    /// The settings `fields` of a block.
    pub fn numbers(place: &Place, fields: &[Field], values: &[Value]) -> Vec<Cell> {
        let pairs = fields.iter().zip(values);
        pairs.map(|(f, v)| Cell::number(place, *f, v)).collect()
    }

    /// `note`, which an instrument may be without.
    pub fn pitch(place: &Place, note: Option<&str>) -> Cell {
        let pitch = note.and_then(rivet_compiler::pitch).map(|p| p as i16 / 16);
        let highest = i16::from(LOWEST_KEY) + i16::from(KEYS) - 1;
        Cell {
            kind: Kind::Pitch,
            field: Field {
                name: "note",
                low: LOWEST_KEY.into(),
                high: highest,
                default: 60,
            },
            value: Value {
                number: pitch.unwrap_or(60),
                origin: match note {
                    Some(_) => Origin::Written,
                    None => Origin::Default,
                },
            },
            place: Some(place.clone()),
        }
    }

    /// The `speed` of a song.
    pub fn tempo(place: &Place, value: &Value) -> Cell {
        Cell {
            kind: Kind::Tempo,
            ..Cell::number(place, SPEED, value)
        }
    }

    /// The length of a track.
    pub fn steps(place: &Place, notes: &str) -> Cell {
        let notes = Notes::new(notes);
        let count = notes.words().len() as i16;
        let field = Field {
            name: "steps",
            low: 1,
            high: MAX_STEPS as i16,
            default: 1,
        };
        let value = Value {
            number: count,
            origin: Origin::Written,
        };
        Cell {
            kind: Kind::Steps(Box::new(notes)),
            ..Cell::number(place, field, &value)
        }
    }

    /// Whether digits can be typed.
    pub fn typed(&self) -> bool {
        matches!(self.kind, Kind::Number | Kind::Tempo | Kind::Steps(_))
    }

    /// A switch, with the changes that turn it off and on.
    pub fn switch(name: &'static str, switch: &Switch, turns: [Vec<Edit>; 2]) -> Cell {
        Cell {
            kind: Kind::Switch(turns),
            field: Field {
                name,
                low: 0,
                high: 1,
                default: 0,
            },
            value: Value {
                number: switch.on.into(),
                origin: switch.origin.clone(),
            },
            place: None,
        }
    }

    #[cfg(test)]
    pub fn name(&self) -> &str {
        self.field.name
    }

    /// The changes that turn a switch the other way.
    #[cfg(test)]
    pub fn turned(&self) -> Vec<Edit> {
        self.edits(1 - self.value.number)
    }

    pub fn locked(&self) -> bool {
        matches!(self.value.origin, Origin::Computed(_))
    }

    /// The number next to `number` that the setting can have.
    pub fn allowed(&self, number: i16) -> i16 {
        let number = number.clamp(self.field.low, self.field.high);
        match (self.field.name, number) {
            // Waves have 1, 2 or 4.
            ("cycles", 3) if self.value.number > 3 => 2,
            ("cycles", 3) => 4,
            _ => number,
        }
    }

    pub fn edits(&self, number: i16) -> Vec<Edit> {
        let key = self.field.name;
        match (&self.kind, &self.place) {
            (Kind::Switch(turns), _) => turns[usize::from(number != 0)].clone(),
            (Kind::Steps(notes), Some(place)) => {
                let mut notes = notes.clone();
                notes.resize(number.max(1) as usize);
                vec![Edit::string(place.clone(), "notes", &notes.text())]
            }
            (Kind::Number | Kind::Tempo, Some(place)) => {
                vec![Edit::number(place.clone(), key, number)]
            }
            (Kind::Pitch, Some(place)) => {
                vec![Edit::string(place.clone(), key, &word(number as u8))]
            }
            (_, None) => Vec::new(),
        }
    }

    /// The change that leaves the setting out.
    pub fn unset(&self) -> Option<Edit> {
        let place = self.place.clone()?;
        let written = self.value.origin == Origin::Written;
        let can = written && !matches!(self.kind, Kind::Steps(_));
        can.then(|| Edit::Unset(place, self.field.name.to_owned()))
    }

    pub fn show(&self) -> String {
        match (&self.kind, &self.value.origin) {
            (Kind::Pitch, Origin::Default) => "none".to_owned(),
            (Kind::Pitch, _) => word(self.value.number as u8),
            (Kind::Switch(_), _) if self.value.number != 0 => "on".to_owned(),
            (Kind::Switch(_), _) => "off".to_owned(),
            (Kind::Tempo, _) => {
                let speed = self.value.number;
                format!("{speed}  {} bpm", beats(speed))
            }
            (Kind::Number | Kind::Steps(_), _) => self.value.number.to_string(),
        }
    }

    /// How far it is between its limits.
    pub fn part(&self) -> f32 {
        let (low, high) = (f32::from(self.field.low), f32::from(self.field.high));
        ((f32::from(self.value.number) - low) / (high - low).max(1.0)).clamp(0.0, 1.0)
    }
}
