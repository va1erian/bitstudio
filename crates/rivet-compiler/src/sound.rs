//! Sounds and songs, written as notes, become entries of the notes table.
//!
//! A track is `[wave, volume, decay, speed, slide, steps, step...]`; a step is
//! 0 for silence, 1 to hold, or a pitch in sixteenths of a semitone. A song is
//! `[tracks, track position...]`. Position 0 is never used, so that it can
//! mean "nothing" in the prelude.

use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Name, Setting};

use crate::context::{Checked, Context, Symbol};
use crate::types::Type;

/// Voices a song can use; the prelude keeps the others for effects.
const MAX_TRACKS: usize = 4;
const MAX_STEPS: usize = 1024;
const WAVES: [&str; 5] = ["square", "pulse", "triangle", "saw", "noise"];

struct Track {
    wave: u16,
    volume: u16,
    decay: u16,
    speed: u16,
    slide: i16,
    steps: Vec<u16>,
}

impl Track {
    fn new(speed: u16) -> Track {
        Track {
            wave: 0,
            volume: 12,
            decay: 0,
            speed,
            slide: 0,
            steps: Vec::new(),
        }
    }

    fn words(self) -> Vec<i32> {
        let slide = self.slide as u16;
        let head = [
            self.wave,
            self.volume,
            self.decay,
            self.speed,
            slide,
            self.steps.len() as u16,
        ];
        head.into_iter().chain(self.steps).map(i32::from).collect()
    }
}

/// Declares `sound NAME { .. }`.
pub fn sound<'a>(cx: &mut Context<'a>, name: &'a Name, settings: &'a [Setting]) {
    let at = track(cx, name.span, settings, Track::new(4)).map(|track| store(cx, track.words()));
    cx.declare(name, Symbol::Value(Type::Sound, at.unwrap_or(0)));
}

/// Declares `music NAME { .. }`.
pub fn music<'a>(
    cx: &mut Context<'a>,
    name: &'a Name,
    settings: &'a [Setting],
    tracks: &'a [Vec<Setting>],
) {
    let at = song(cx, name, settings, tracks);
    cx.declare(name, Symbol::Value(Type::Music, at.unwrap_or(0)));
}

fn song<'a>(
    cx: &mut Context<'a>,
    name: &'a Name,
    settings: &'a [Setting],
    tracks: &'a [Vec<Setting>],
) -> Checked<i32> {
    let mut speed = 6;
    for setting in settings {
        match setting.key.text.as_str() {
            "speed" => speed = number(cx, &setting.value, 1..=60)? as u16,
            _ => return cx.error(setting.key.span, "a song has only `speed` and its tracks"),
        }
    }
    if tracks.is_empty() || tracks.len() > MAX_TRACKS {
        return cx.error(
            name.span,
            format!("a song has between 1 and {MAX_TRACKS} tracks"),
        );
    }
    let mut words = vec![tracks.len() as i32];
    for settings in tracks {
        let track = track(cx, name.span, settings, Track::new(speed))?;
        words.push(store(cx, track.words()));
    }
    Ok(store(cx, words))
}

fn store(cx: &mut Context<'_>, words: Vec<i32>) -> i32 {
    let pool = &mut cx.tables[cx.pools.notes.index()].data;
    let at = pool.len();
    pool.extend(words);
    at as i32
}

fn track<'a>(
    cx: &mut Context<'a>,
    span: Span,
    settings: &'a [Setting],
    mut track: Track,
) -> Checked<Track> {
    for Setting { key, value } in settings {
        match key.text.as_str() {
            "wave" => track.wave = wave(cx, value)?,
            "volume" => track.volume = number(cx, value, 0..=15)? as u16,
            "decay" => track.decay = number(cx, value, 0..=60)? as u16,
            "speed" => track.speed = number(cx, value, 1..=60)? as u16,
            "slide" => track.slide = number(cx, value, -256..=256)?,
            "notes" => track.steps = notes(cx, value)?,
            other => {
                let help = "there are `wave`, `volume`, `decay`, `speed`, `slide` and `notes`";
                return cx.error_help(key.span, format!("there is no setting `{other}`"), help);
            }
        }
    }
    if track.steps.is_empty() {
        return cx.error(span, "`notes` is missing");
    }
    Ok(track)
}

fn number<'a>(
    cx: &mut Context<'a>,
    value: &'a Expr,
    range: std::ops::RangeInclusive<i16>,
) -> Checked<i16> {
    let number = cx.eval(value, Type::I16)? as i16;
    if !range.contains(&number) {
        let message = format!("this goes from {} to {}", range.start(), range.end());
        return cx.error(value.span, message);
    }
    Ok(number)
}

fn wave(cx: &mut Context<'_>, value: &Expr) -> Checked<u16> {
    let known = match &value.kind {
        ExprKind::Name(name) => WAVES.iter().position(|wave| wave == name),
        _ => None,
    };
    match known {
        Some(index) => Ok(index as u16),
        None => cx.error(value.span, format!("a wave is one of {}", WAVES.join(", "))),
    }
}

fn notes(cx: &mut Context<'_>, value: &Expr) -> Checked<Vec<u16>> {
    let ExprKind::Str(text) = &value.kind else {
        return cx.error(value.span, "notes are written as a string");
    };
    let mut steps = Vec::new();
    for word in text.split_whitespace().filter(|word| *word != "|") {
        match step(word) {
            Some(step) => steps.push(step),
            None => {
                let help = "a note is like `C4`, `F#3` or `Bb5`; `.` is silence and `-` holds";
                return cx.error_help(value.span, format!("`{word}` is not a note"), help);
            }
        }
    }
    if steps.is_empty() || steps.len() > MAX_STEPS {
        let message = format!("a track has between 1 and {MAX_STEPS} steps");
        return cx.error(value.span, message);
    }
    Ok(steps)
}

fn step(word: &str) -> Option<u16> {
    match word {
        "." => return Some(0),
        "-" => return Some(1),
        _ => {}
    }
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
