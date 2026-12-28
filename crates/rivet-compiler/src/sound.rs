//! Sounds and songs, written as notes, become entries of two tables: the
//! steps, a byte each, and the notes, which say what to do with them.
//!
//! A step is 0 for silence, 1 to hold, a MIDI note number, or [`HIT`] + `k`
//! for the `k`th instrument that the track strikes by name. In the notes, a
//! track is `[instrument, decay, slide, vibrato, volume, speed, first step,
//! end]`, `end` being the position after its last step. Before it, the `k`th
//! from the back, is `[instrument, decay, slide, vibrato, pitch]` for each
//! instrument struck by name. A song is `[tracks, track position...]`.
//! The instrument of an effect may have [`ONLY_SAMPLES`] added to it, and has its
//! priority above that, from [`ABOVE`] on, where a track of a song has its layer. At position 0
//! are only zeros, as many as a track has, so that it can mean "nothing" in the prelude.
//!
//! For a machine that plays them by itself they go to `Assets::score` instead,
//! and are numbered from 1.

use std::collections::{HashMap, HashSet};

use rivet_mir::score::{Step, Style, Track};
use rivet_mir::{Kind as Project, Target};
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Group, Setting};

use crate::context::{Checked, Context, Symbol};
use crate::instruments::{self, Manner};
use crate::settings::{LAYER, PRIORITY, SPEED, VOLUME};
use crate::types::Type;

/// The most tracks that a song has in any [`Project`], one for each of its voices.
pub const MAX_TRACKS: usize = Project::Space.song_voices();
/// The most steps of a track.
pub const MAX_STEPS: usize = 1024;
/// What a track plays that names no instrument.
pub const DEFAULT: &str = "lead";
/// The frames a step of a sound lasts unless it says otherwise.
pub const SOUND_SPEED: i16 = 4;
/// The numbers in the notes that describe a track.
pub const TRACK_WORDS: usize = 8;
/// Marks a step that names an instrument. MIDI note numbers end below.
const HIT: u8 = 0x80;
/// The most instruments a track can strike by name: what is left of a byte.
const MAX_HITS: usize = 0x100 - HIT as usize;
/// Marks an effect that has only samples, beside the number of its instrument.
const ONLY_SAMPLES: i32 = 0x100;
/// The bit of that word from which on an effect has its priority, and a track its layer.
const ABOVE: u32 = 9;

/// Declares `sound NAME { .. }`.
pub fn sound<'a>(cx: &mut Context<'a>, group: &'a Group) {
    let track = track(cx, group.name.span, &group.settings, Kind::Sound);
    let value = track.map_or(0, |track| {
        if cx.target.plays_scores() {
            cx.score.effects.push(track);
            cx.score.effects.len() as i32
        } else {
            let at = store_track(cx, &track);
            let mut marks = i32::from(track.priority) << ABOVE;
            if cx.target == Target::MegaDrive && only_samples(cx, &track) {
                marks |= ONLY_SAMPLES;
            }
            cx.tables[cx.pools.notes.index()].data[at as usize] |= marks;
            at
        }
    });
    stored(cx, group.name.span);
    cx.declare(&group.name, Symbol::number(Type::Sound, value));
}

/// Whether every note of a track is one of a sample.
fn only_samples(cx: &Context<'_>, track: &Track) -> bool {
    let mut struck = track.steps.iter().filter_map(|step| match step {
        Step::Note(_) => Some(track.style.instrument),
        Step::Hit(style, _) => Some(style.instrument),
        _ => None,
    });
    struck.all(|number| cx.instruments.is_sample(number))
}

/// Declares `music NAME { .. }`.
pub fn music<'a>(cx: &mut Context<'a>, group: &'a Group) {
    let song = song(cx, group);
    let value = song.map_or(0, |tracks| {
        if cx.target.plays_scores() {
            cx.score.songs.push(tracks);
            cx.score.songs.len() as i32
        } else {
            let mut words = vec![tracks.len() as i32];
            for track in &tracks {
                let at = store_track(cx, track);
                let layer = i32::from(track.layer) << ABOVE;
                cx.tables[cx.pools.notes.index()].data[at as usize] |= layer;
                words.push(at);
            }
            store(cx, words)
        }
    });
    stored(cx, group.name.span);
    cx.declare(&group.name, Symbol::number(Type::Music, value));
}

fn song<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<Vec<Track>> {
    let mut speed = SPEED.default;
    for setting in &group.settings {
        match setting.key.text.as_str() {
            "speed" => speed = cx.number(&setting.value, &SPEED)?,
            _ => return cx.error(setting.key.span, "a song has only `speed` and its tracks"),
        }
    }
    let tracks = &group.groups;
    let most = cx.target.kind().song_voices();
    if tracks.is_empty() || tracks.len() > most {
        let message = format!("a song has between 1 and {most} tracks");
        return cx.error(group.name.span, message);
    }
    let mut checked = Vec::new();
    for block in tracks {
        if block.name.text != "track" || !block.groups.is_empty() {
            return cx.error(block.name.span, "a song has only `speed` and its tracks");
        }
        let kind = Kind::Track(speed);
        checked.push(track(cx, group.name.span, &block.settings, kind)?);
    }
    Ok(checked)
}

/// Notes what the pools of the sounds grew with, in case that was too much.
fn stored(cx: &mut Context<'_>, span: Span) {
    for table in [cx.pools.notes, cx.pools.steps] {
        cx.filled(table, span);
    }
}

fn store(cx: &mut Context<'_>, words: Vec<i32>) -> i32 {
    let pool = &mut cx.tables[cx.pools.notes.index()].data;
    let at = pool.len();
    pool.extend(words);
    at as i32
}

/// Stores a track, and before it the instruments it strikes by name, and returns
/// its position.
fn store_track(cx: &mut Context<'_>, track: &Track) -> i32 {
    let mut hits = Vec::new();
    let mut numbers = HashMap::new();
    let steps: Vec<i32> = track
        .steps
        .iter()
        .map(|&step| match step {
            Step::Silence => 0,
            Step::Hold => 1,
            Step::Note(note) => note.into(),
            Step::Hit(style, note) => *numbers.entry((style, note)).or_insert_with(|| {
                hits.push((style, note));
                i32::from(HIT) + hits.len() as i32 - 1
            }),
        })
        .collect();
    // Backwards, so that the `k`th is found from the track's position alone.
    for &(style, note) in hits.iter().rev() {
        let mut words = style_words(style).to_vec();
        words.push(sixteenths(note).into());
        store(cx, words);
    }
    let pool = &mut cx.tables[cx.pools.steps.index()].data;
    let first = pool.len() as i32;
    pool.extend(steps);
    let end = pool.len() as i32;
    let mut words = style_words(track.style).to_vec();
    words.extend([track.volume.into(), track.speed.into(), first, end]);
    store(cx, words)
}

fn style_words(style: Style) -> [i32; 4] {
    let slide = i32::from(style.slide as u16);
    let (decay, vibrato) = (style.decay.into(), style.vibrato.into());
    [style.instrument.into(), decay, slide, vibrato]
}

/// The pitch of a MIDI note.
fn sixteenths(note: u8) -> u16 {
    u16::from(note) * 16
}

/// What settings are those of.
enum Kind {
    Sound,
    /// A track of a song, with the speed of that.
    Track(i16),
}

fn track<'a>(
    cx: &mut Context<'a>,
    span: Span,
    settings: &'a [Setting],
    kind: Kind,
) -> Checked<Track> {
    let mut speed = match kind {
        Kind::Sound => SOUND_SPEED,
        Kind::Track(speed) => speed,
    };
    let mut priority = PRIORITY.default;
    let mut layer = LAYER.default;
    let mut volume = VOLUME.default;
    let mut steps = Vec::new();
    let mut instrument = None;
    let mut own = Vec::new();
    for setting in settings {
        let Setting { key, value } = setting;
        match key.text.as_str() {
            "instrument" => instrument = Some(value),
            "volume" => volume = cx.number(value, &VOLUME)?,
            "priority" if matches!(kind, Kind::Sound) => {
                priority = cx.number(value, &PRIORITY)?;
            }
            "priority" => return cx.error(key.span, "only a `sound` has a `priority`"),
            "layer" if matches!(kind, Kind::Sound) => {
                return cx.error(key.span, "only a track of a song has a `layer`");
            }
            "layer" if cx.target.kind() == Project::Flat => {
                return cx.error(key.span, "only 3D projects have layers");
            }
            "layer" => layer = cx.number(value, &LAYER)?,
            "speed" => speed = cx.number(value, &SPEED)?,
            "notes" => steps = notes(cx, value)?,
            // What the track says counts more than what its instrument does.
            "decay" | "slide" | "vibrato" => own.push(setting),
            other => {
                let help = match kind {
                    Kind::Sound => {
                        "there are `instrument`, `volume`, `decay`, `speed`, `slide`, \
                        `vibrato`, `priority` and `notes`"
                    }
                    Kind::Track(_) if cx.target.kind() == Project::Space => {
                        "there are `instrument`, `volume`, `decay`, `speed`, `slide`, \
                        `vibrato`, `layer` and `notes`"
                    }
                    Kind::Track(_) => {
                        "there are `instrument`, `volume`, `decay`, `speed`, `slide`, \
                        `vibrato` and `notes`"
                    }
                };
                return cx.error_help(key.span, format!("there is no setting `{other}`"), help);
            }
        }
    }
    if steps.is_empty() {
        return cx.error(span, "`notes` is missing");
    }
    let (number, mut manner) = match instrument {
        Some(value) => named(cx, value)?,
        None if steps.iter().any(|step| matches!(step, Step::Note(_))) => {
            instruments::number(cx, span, DEFAULT)?
        }
        // It only strikes instruments by name.
        None => (0, Manner::default()),
    };
    for setting in own {
        manner.set(cx, setting)?;
    }
    let pitches = steps.iter().filter_map(|step| match step {
        Step::Note(note) => Some(sixteenths(*note)),
        _ => None,
    });
    if instrument.is_some() || pitches.clone().next().is_some() {
        instruments::struck(cx, span, (number, manner), pitches);
    }
    Ok(Track {
        style: style(number, manner),
        volume: volume as u8,
        speed: speed as u8,
        priority: priority as u8,
        layer: layer as u8,
        steps,
    })
}

fn style(instrument: u16, manner: Manner) -> Style {
    Style {
        instrument: instrument as u8,
        decay: manner.decay as u8,
        slide: manner.slide,
        vibrato: manner.vibrato as u8,
    }
}

fn named(cx: &mut Context<'_>, value: &Expr) -> Checked<(u16, Manner)> {
    let ExprKind::Name(name) = &value.kind else {
        return cx.error(value.span, "expected the name of an instrument");
    };
    instruments::number(cx, value.span, name)
}

fn notes(cx: &mut Context<'_>, value: &Expr) -> Checked<Vec<Step>> {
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
    let hits = steps.iter().filter_map(|step| match step {
        Step::Hit(style, note) => Some((style, note)),
        _ => None,
    });
    if hits.collect::<HashSet<_>>().len() > MAX_HITS {
        let message = format!("a track names at most {MAX_HITS} different instruments");
        return cx.error(value.span, message);
    }
    Ok(steps)
}

/// The step that strikes the instrument `name` at its own pitch.
fn hit(cx: &mut Context<'_>, span: Span, name: &str) -> Checked<Step> {
    let Some(note) = cx.instruments.note_of(name) else {
        let help = "a note is like `C4`, `F#3` or `Bb5`, or an instrument with a `note` of its \
            own, such as `kick`; `.` is silence and `-` holds";
        return cx.error_help(span, format!("`{name}` is not a note"), help);
    };
    let (number, manner) = instruments::number(cx, span, name)?;
    instruments::struck(cx, span, (number, manner), [sixteenths(note)].into_iter());
    Ok(Step::Hit(style(number, manner), note))
}

fn step(word: &str) -> Option<Step> {
    match word {
        "." => Some(Step::Silence),
        "-" => Some(Step::Hold),
        note => midi(note).map(Step::Note),
    }
}

/// The pitch of a note such as `C#4`: its MIDI number times 16.
pub fn pitch(word: &str) -> Option<u16> {
    midi(word).map(sixteenths)
}

/// The MIDI number of a note such as `C#4`.
pub fn midi(word: &str) -> Option<u8> {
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
    Some(((octave + 1) * 12_i32 + semitone + shift) as u8)
}

#[cfg(test)]
mod tests {
    use super::{Step, step};
    use rivet_mir::score::LOWEST_NOTE;

    #[test]
    fn notes_become_midi_pitches() {
        assert_eq!(step("A4"), Some(Step::Note(69)));
        assert_eq!(step("C#4"), Some(Step::Note(61)));
        assert_eq!(step("Bb3"), Some(Step::Note(58)));
        assert_eq!(step("Cb1"), Some(Step::Note(LOWEST_NOTE)));
        assert_eq!(step("."), Some(Step::Silence));
        for wrong in ["H4", "C", "C9", "C+4", "C+", "c4", "C##4", "é"] {
            assert_eq!(step(wrong), None, "{wrong}");
        }
    }
}
