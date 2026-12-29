//! The programs that previews run. They use only the public language: a sound
//! file with the project's instruments and one thing to play, and the code that
//! plays it.

use rivet_compiler::DEFAULT_INSTRUMENT;
use rivet_compiler::settings::Field;
use rivet_machine::Button;
use rivet_project::Kind as Project;
use serde::{Deserialize, Serialize};

use super::{Book, Kind, Piece, Recordings, Step, TRACK, Track};
use crate::text::{Edit, Notes, edited};

/// The keys of the keyboard, C1 to B8: every note that `notes` can name.
pub const KEYS: u8 = 96;
/// The MIDI number of the first key.
pub const LOWEST_KEY: u8 = 24;

/// How long before the wanted place a piece may start, so that the notes that
/// sound there have been struck.
const RUN_UP: u32 = 120;

/// The steps of a key's note, and the frames each lasts: 16 seconds.
const HELD: (usize, i16) = (16, 60);

const LETTERS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// The word for a MIDI number in `notes`.
pub fn word(pitch: u8) -> String {
    let letter = LETTERS[usize::from(pitch % 12)];
    format!("{letter}{}", i32::from(pitch / 12) - 1)
}

/// What a preview plays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    /// The kind of project it is, and so the machines that play it.
    pub project: Project,
    /// The program's sound file.
    pub sounds: String,
    /// Its code. The backdrop turns green as soon as it listens.
    pub code: String,
    /// The recordings its instruments play.
    pub recordings: Recordings,
    /// The frame of the piece at which it begins.
    pub start: u32,
    /// The frame of the piece at which an effect is over.
    pub end: Option<u32>,
    /// Whether it plays the keys of a keyboard instead of a piece.
    pub keys: bool,
}

/// What a key sounds like: an instrument, and what a track says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    /// The name of the instrument.
    pub instrument: String,
    /// The settings that are not the instrument's own.
    pub settings: Vec<(&'static str, i16)>,
}

impl Voice {
    /// An instrument as it is.
    pub fn plain(instrument: &str) -> Voice {
        Voice {
            instrument: instrument.to_owned(),
            settings: Vec::new(),
        }
    }

    /// The instrument of a track, played as the track does.
    pub fn of(track: &Track) -> Voice {
        let written = |(field, value): (&Field, &super::Value)| {
            let own =
                value.origin != super::Origin::Default && !matches!(field.name, "speed" | "layer");
            own.then_some((field.name, value.number))
        };
        let instrument = track.instrument.as_deref();
        Voice {
            // One that only strikes others by name says nothing of its own.
            instrument: instrument.unwrap_or(DEFAULT_INSTRUMENT).to_owned(),
            settings: TRACK
                .iter()
                .zip(&track.settings)
                .filter_map(written)
                .collect(),
        }
    }
}

const LISTEN: &str = "on start { screen.backdrop(color(0, 255, 0)); }\n";

impl Book {
    fn instrument_texts(&self) -> String {
        let all = self.instruments.values().flatten();
        let good = all.filter(|i| i.problems.everywhere().is_none());
        good.map(|i| format!("{}\n", i.text)).collect()
    }

    /// A program that plays `piece` when Start is pressed, from shortly before
    /// the frame `from`. The tracks whose place in `silent` is true are not
    /// heard.
    pub fn script(&self, piece: &Piece, from: u32, silent: &[bool]) -> Script {
        let start = start(piece, from);
        let mut edits = Vec::new();
        for (number, track) in piece.tracks.iter().enumerate() {
            let place = piece.track_place(number);
            if silent.get(number) == Some(&true) {
                edits.push(Edit::number(place.clone(), "volume", 0));
            }
            if start > 0 {
                let notes = turned(piece.kind, track, start);
                edits.push(Edit::string(place, "notes", &notes));
            }
        }
        let play = match piece.kind {
            Kind::Song => "play_music",
            Kind::Effect => "play",
        };
        // Edits of a declaration that parses, which one with a mistake may not.
        let text = edited(&piece.text, &edits).unwrap_or_else(|| piece.text.clone());
        Script {
            project: self.project,
            sounds: format!("{}{text}\n", self.instrument_texts()),
            code: format!(
                "{LISTEN}system listen {{ if pad.pressed.start {{ {play}({}); }} }}\n",
                piece.name
            ),
            recordings: self.recordings.clone(),
            start,
            end: piece.effect_frames(),
            keys: false,
        }
    }

    /// A program that plays the key whose number, from 1 on, the pads say, for
    /// as long as they do.
    pub fn keyboard(&self, voice: &Voice) -> Script {
        let settings = voice.settings.iter();
        let settings: String = settings
            .map(|(key, number)| format!("{key}: {number}, "))
            .collect();
        let (steps, speed) = HELD;
        let held = " -".repeat(steps - 1);
        let key = |key: u8| {
            format!(
                "music KEY{key} {{ speed: {speed}, track {{ instrument: {}, {settings}\
                 notes: \"{}{held}\" }} }}\n",
                voice.instrument,
                word(LOWEST_KEY + key)
            )
        };
        let songs: String = (0..KEYS).map(key).collect();
        let names: Vec<String> = (0..KEYS).map(|key| format!("KEY{key}")).collect();
        let buttons = key_buttons(self.project).iter();
        let buttons: String = buttons
            .map(|(pad, button, weight)| {
                let pad = ["pad", "pad2"][*pad];
                format!("    if {pad}.{} {{ key += {weight}; }}\n", button.name())
            })
            .collect();
        Script {
            project: self.project,
            sounds: format!("{}{songs}", self.instrument_texts()),
            code: format!(
                "let KEYS: [music; {KEYS}] = [{}];\nlet mut down: u16 = 0;\n\
                 {LISTEN}system listen {{\n    let mut key: u16 = 0;\n{}    \
                 if key != down {{\n        down = key;\n        \
                 if key == 0 {{ stop_music(); }} else {{ play_music(KEYS[key - 1]); }}\n    \
                 }}\n}}\n",
                names.join(", "),
                buttons
            ),
            recordings: self.recordings.clone(),
            start: 0,
            end: None,
            keys: true,
        }
    }
}

/// The buttons that together say a key's number: the pad of each, and what it adds. Whoever
/// presses them begins with the last that is not too much; then no two of them are opposite
/// directions, of which the consoles drop one.
///
/// A PlayStation is played with the first pad alone: the emulator has no other.
pub(crate) const fn key_buttons(project: Project) -> &'static [(usize, Button, u8)] {
    match project {
        Project::Flat => &[
            (0, Button::A, 1),
            (0, Button::B, 2),
            (0, Button::C, 4),
            (1, Button::A, 8),
            (1, Button::B, 16),
            (1, Button::C, 32),
            (0, Button::Up, 64),
        ],
        Project::Space => &[
            (0, Button::A, 1),
            (0, Button::B, 2),
            (0, Button::C, 4),
            (0, Button::Up, 8),
            (0, Button::Down, 16),
            (0, Button::Left, 24),
            (0, Button::Right, 48),
            (0, Button::Start, 72),
        ],
    }
}

/// The latest frame, not after `from`, at which every track begins a step and
/// from which every note that sounds at `from` is heard from its beginning. If
/// there is none within [`RUN_UP`], the one with the longest run-up; if tracks
/// begin steps together nowhere near, the beginning.
fn start(piece: &Piece, from: u32) -> u32 {
    let speeds = || piece.tracks.iter().map(|track| track.speed.max(1));
    let together = |frame: &u32| speeds().all(|speed| frame.is_multiple_of(speed));
    let struck = piece
        .tracks
        .iter()
        .map(|track| struck(piece.kind, track, from));
    let wanted = struck.min().unwrap_or(from);
    let first = from.saturating_sub(RUN_UP);
    let good = (first..=wanted).rev().find(together);
    good.or_else(|| (first..=from).find(together)).unwrap_or(0)
}

/// The frame at which the note that sounds at `frame` was struck, or `frame`.
fn struck(kind: Kind, track: &Track, frame: u32) -> u32 {
    let count = track.steps.len() as u32;
    let step = frame / track.speed.max(1);
    if count == 0 || (kind == Kind::Effect && step >= count) {
        return frame;
    }
    let mut at = step;
    while at > 0 && track.steps[(at % count) as usize] == Step::Hold {
        at -= 1;
        if step - at > count {
            return frame;
        }
    }
    at * track.speed
}

/// The notes of a track from `start` on.
fn turned(kind: Kind, track: &Track, start: u32) -> String {
    let notes = Notes::new(&track.notes);
    let words = notes.words();
    let step = (start / track.speed.max(1)) as usize;
    let turned: Vec<&str> = match kind {
        Kind::Song => {
            let (before, after) = words.split_at(step % words.len().max(1));
            after.iter().chain(before).map(String::as_str).collect()
        }
        Kind::Effect => words.iter().skip(step).map(String::as_str).collect(),
    };
    if turned.is_empty() {
        return ".".to_owned();
    }
    turned.join(" ")
}
