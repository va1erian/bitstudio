//! Sounds and songs, written as notes, become entries of the notes table.
//!
//! A track is `[instrument, decay, slide, vibrato, volume, speed, steps,
//! step...]`; a step is 0 for silence, 1 to hold, a pitch in sixteenths of a
//! semitone, or [`HIT`] and the position of `[instrument, decay, slide,
//! vibrato, pitch]`, for an instrument that is struck by its name. A song is
//! `[tracks, track position...]`. Position 0 is never used, so that it can
//! mean "nothing" in the prelude.

use std::collections::HashMap;

use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Group, Setting};

use crate::context::{Checked, Context, Symbol};
use crate::instruments::{self, Manner};
use crate::settings::{SPEED, VOLUME};
use crate::types::Type;

/// Voices a song can use; the prelude keeps the others for effects.
pub const MAX_TRACKS: usize = 4;
/// The most steps of a track.
pub const MAX_STEPS: usize = 1024;
/// What a track plays that names no instrument.
pub const DEFAULT: &str = "lead";
/// The frames a step of a sound lasts unless it says otherwise.
pub const SOUND_SPEED: i16 = 4;
/// Marks a step that names an instrument. The table of notes has at most
/// 16384 entries, and pitches end far below.
const HIT: u16 = 0x8000;

/// Declares `sound NAME { .. }`.
pub fn sound<'a>(cx: &mut Context<'a>, group: &'a Group) {
    let at = track(cx, group.name.span, &group.settings, SOUND_SPEED);
    cx.declare(&group.name, Symbol::Value(Type::Sound, at.unwrap_or(0)));
}

/// Declares `music NAME { .. }`.
pub fn music<'a>(cx: &mut Context<'a>, group: &'a Group) {
    let at = song(cx, group);
    cx.declare(&group.name, Symbol::Value(Type::Music, at.unwrap_or(0)));
}

fn song<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<i32> {
    let mut speed = SPEED.default;
    for setting in &group.settings {
        match setting.key.text.as_str() {
            "speed" => speed = cx.number(&setting.value, &SPEED)?,
            _ => return cx.error(setting.key.span, "a song has only `speed` and its tracks"),
        }
    }
    let tracks = &group.groups;
    if tracks.is_empty() || tracks.len() > MAX_TRACKS {
        return cx.error(
            group.name.span,
            format!("a song has between 1 and {MAX_TRACKS} tracks"),
        );
    }
    let mut words = vec![tracks.len() as i32];
    for block in tracks {
        if block.name.text != "track" || !block.groups.is_empty() {
            return cx.error(block.name.span, "a song has only `speed` and its tracks");
        }
        words.push(track(cx, group.name.span, &block.settings, speed)?);
    }
    Ok(store(cx, words))
}

fn store(cx: &mut Context<'_>, words: Vec<i32>) -> i32 {
    let pool = &mut cx.tables[cx.pools.notes.index()].data;
    let at = pool.len();
    pool.extend(words);
    at as i32
}

/// Stores a track and returns its position.
fn track<'a>(
    cx: &mut Context<'a>,
    span: Span,
    settings: &'a [Setting],
    mut speed: i16,
) -> Checked<i32> {
    let mut volume = VOLUME.default;
    let mut steps = Vec::new();
    let mut instrument = None;
    let mut own = Vec::new();
    for setting in settings {
        let Setting { key, value } = setting;
        match key.text.as_str() {
            "instrument" => instrument = Some(value),
            "volume" => volume = cx.number(value, &VOLUME)?,
            "speed" => speed = cx.number(value, &SPEED)?,
            "notes" => steps = notes(cx, value)?,
            // What the track says counts more than what its instrument does.
            "decay" | "slide" | "vibrato" => own.push(setting),
            other => {
                let help = "there are `instrument`, `volume`, `decay`, `speed`, `slide`, \
                    `vibrato` and `notes`";
                return cx.error_help(key.span, format!("there is no setting `{other}`"), help);
            }
        }
    }
    if steps.is_empty() {
        return cx.error(span, "`notes` is missing");
    }
    let (number, mut manner) = match instrument {
        Some(value) => named(cx, value)?,
        None if steps.iter().any(|&step| (2..HIT).contains(&step)) => {
            let (number, instrument) = instruments::number(cx, span, DEFAULT)?;
            (number, instrument.manner)
        }
        // It only strikes instruments by name.
        None => (0, Manner::default()),
    };
    for setting in own {
        manner.set(cx, setting)?;
    }
    let pitches = steps.iter().copied().filter(|step| (2..HIT).contains(step));
    if instrument.is_some() || pitches.clone().next().is_some() {
        instruments::struck(cx, span, number, pitches);
    }
    let mut words = manner_words(number, manner).to_vec();
    words.extend([i32::from(volume), i32::from(speed), steps.len() as i32]);
    words.extend(steps.into_iter().map(i32::from));
    Ok(store(cx, words))
}

fn manner_words(instrument: u16, manner: Manner) -> [i32; 4] {
    let slide = i32::from(manner.slide as u16);
    let (decay, vibrato) = (manner.decay.into(), manner.vibrato.into());
    [instrument.into(), decay, slide, vibrato]
}

fn named(cx: &mut Context<'_>, value: &Expr) -> Checked<(u16, Manner)> {
    let ExprKind::Name(name) = &value.kind else {
        return cx.error(value.span, "expected the name of an instrument");
    };
    let (number, instrument) = instruments::number(cx, value.span, name)?;
    Ok((number, instrument.manner))
}

fn notes(cx: &mut Context<'_>, value: &Expr) -> Checked<Vec<u16>> {
    let ExprKind::Str(text) = &value.kind else {
        return cx.error(value.span, "notes are written as a string");
    };
    let mut steps = Vec::new();
    let mut struck = HashMap::new();
    for word in text.split_whitespace().filter(|word| *word != "|") {
        let step = match step(word).or_else(|| struck.get(word).copied()) {
            Some(step) => step,
            None => {
                let step = hit(cx, value.span, word)?;
                struck.insert(word, step);
                step
            }
        };
        steps.push(step);
    }
    if steps.is_empty() || steps.len() > MAX_STEPS {
        let message = format!("a track has between 1 and {MAX_STEPS} steps");
        return cx.error(value.span, message);
    }
    Ok(steps)
}

/// The step that strikes the instrument `name` at its own pitch.
fn hit(cx: &mut Context<'_>, span: Span, name: &str) -> Checked<u16> {
    let Some(pitch) = cx.instruments.note_of(name) else {
        let help = "a note is like `C4`, `F#3` or `Bb5`, or an instrument with a `note` of its \
            own, such as `kick`; `.` is silence and `-` holds";
        return cx.error_help(span, format!("`{name}` is not a note"), help);
    };
    let (number, instrument) = instruments::number(cx, span, name)?;
    instruments::struck(cx, span, number, [pitch].into_iter());
    let mut words = manner_words(number, instrument.manner).to_vec();
    words.push(pitch.into());
    let at = store(cx, words);
    Ok(HIT | at as u16)
}

fn step(word: &str) -> Option<u16> {
    match word {
        "." => Some(0),
        "-" => Some(1),
        note => pitch(note),
    }
}

/// The pitch of a note such as `C#4`: its MIDI number times 16.
pub fn pitch(word: &str) -> Option<u16> {
    let mut chars = word.chars();
    let semitone = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (shift, octave) = match rest.strip_prefix('#') {
        Some(octave) => (1, octave),
        None => rest
            .strip_prefix('b')
            .map_or((0, rest), |octave| (-1, octave)),
    };
    if octave.len() != 1 {
        return None;
    }
    let octave = octave.parse::<i32>().ok().filter(|o| (1..=8).contains(o))?;
    // MIDI numbers C4 as 60.
    Some(((octave + 1) * 12_i32 + semitone + shift) as u16 * 16)
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn notes_become_midi_pitches() {
        assert_eq!(step("A4"), Some(69 * 16));
        assert_eq!(step("C#4"), Some(61 * 16));
        assert_eq!(step("Bb3"), Some(58 * 16));
        assert_eq!(step("."), Some(0));
        for wrong in ["H4", "C", "C9", "C+4", "C+", "c4", "C##4", "é"] {
            assert_eq!(step(wrong), None, "{wrong}");
        }
    }
}
