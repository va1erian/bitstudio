//! Instruments: declarations checked and turned into what each machine plays.
//!
//! An instrument has a part for the FM chip of the Mega Drive and one for the
//! wavetables of the other machines. A program carries only the part for its
//! target, and only of the instruments its notes name. Those that come with
//! the language are in `instruments.rv`; a program may use their names for its
//! own.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::instruments::{
    Envelope, FmInstrument, FmPatch, MAX_HARMONICS, MAX_LEVEL, MAX_WAVES, Operator, WaveInstrument,
    WaveSource, Wavetable,
};
use rivet_syntax::ast::{Expr, ExprKind, File, Group, Item, Setting};
use rivet_syntax::{Diagnostic, Span};

use crate::context::{Checked, Context};
use crate::listing::{Literal, Usage};
use crate::settings::{self, Field};
use crate::sound;
use crate::types::Type;

/// The longest wavetable.
pub const MAX_SWEEP: usize = 16;

/// The most instruments that notes can use: their numbers are bytes, and the
/// Mega Drive's runtime has a use for the last.
pub const MAX_USED: usize = 255;

/// A checked declaration.
#[derive(Clone, Debug)]
pub struct Instrument {
    /// What tracks use unless they say otherwise.
    pub manner: Manner,
    /// The pitch it has when `notes` name it.
    pub note: Option<u16>,
    fm: Option<FmInstrument>,
    wave: Option<WaveInstrument>,
}

/// How the prelude plays the notes of an instrument.
#[derive(Clone, Copy, Debug, Default)]
pub struct Manner {
    /// The volume a note loses per frame, in quarters of a step.
    pub decay: i16,
    /// What its pitch rises per frame, in sixteenths of a semitone.
    pub slide: i16,
    /// How far its pitch swings, in the same unit.
    pub vibrato: i16,
}

/// The instruments that can be named, and those that are.
#[derive(Default)]
pub struct Instruments<'a> {
    /// By name; `None` when the declaration is wrong, which was reported.
    known: HashMap<&'a str, (u16, Option<Instrument>)>,
    /// The names of those that notes use, in the order of their numbers.
    used: Vec<&'a str>,
    /// How many waves the used ones have.
    waves: usize,
    pub fm: Vec<FmInstrument>,
    pub wave: Vec<WaveInstrument>,
}

impl Instruments<'_> {
    /// The pitch that `name` has in `notes`, if it is an instrument with one.
    pub fn note_of(&self, name: &str) -> Option<u16> {
        self.known.get(name)?.1.as_ref()?.note
    }

    /// The room taken so far.
    pub fn usage(&self) -> Usage {
        Usage {
            instruments: self.used.len(),
            waves: self.waves,
        }
    }
}

/// Checks every declaration. The language's own come first in `trees`.
pub fn declare<'a>(cx: &mut Context<'a>, trees: &'a [File]) {
    for item in trees.iter().flat_map(|f| &f.items) {
        let Item::Instrument(group) = item else {
            continue;
        };
        let name = &group.name;
        let instrument = instrument(cx, group).ok();
        let known = cx.instruments.known.get(name.text.as_str());
        if known.is_some_and(|(file, _)| *file != crate::PRELUDE_FILE) {
            let message = format!("the instrument `{}` is already declared", name.text);
            let _ = cx.error::<()>(name.span, message);
            continue;
        }
        let entry = (name.span.file, instrument);
        cx.instruments.known.insert(&name.text, entry);
    }
}

/// Finds an instrument that `notes` or a setting at `span` names, and gives it
/// a number.
pub fn number(cx: &mut Context<'_>, span: Span, name: &str) -> Checked<(u16, Instrument)> {
    let Some((name, (_, instrument))) = cx.instruments.known.get_key_value(name) else {
        let help = "declare an `instrument`, or use one of the language's, such as `piano`";
        return cx.error_help(span, format!("there is no instrument `{name}`"), help);
    };
    let (name, Some(instrument)) = (*name, instrument.clone()) else {
        return Err(crate::context::Reported);
    };
    if let Some(index) = cx.instruments.used.iter().position(|used| *used == name) {
        return Ok((index as u16, instrument));
    }
    let index = cx.instruments.used.len();
    if index >= MAX_USED {
        return cx.error(
            span,
            format!("a program has at most {MAX_USED} instruments"),
        );
    }
    carry(cx, span, name, &instrument)?;
    cx.instruments.used.push(name);
    Ok((index as u16, instrument))
}

/// Puts the target's part of an instrument in the program.
fn carry(cx: &mut Context<'_>, span: Span, name: &str, instrument: &Instrument) -> Checked<()> {
    let missing = |part: &str| {
        let message = format!("the instrument `{name}` cannot be played on this machine");
        (message, format!("give it a `{part} {{ .. }}` part"))
    };
    if cx.target == Target::MegaDrive {
        let Some(fm) = &instrument.fm else {
            let (message, help) = missing("fm");
            return cx.error_help(span, message, help);
        };
        cx.instruments.fm.push(fm.clone());
        return Ok(());
    }
    let Some(wave) = &instrument.wave else {
        let (message, help) = missing("wave");
        return cx.error_help(span, message, help);
    };
    let before = cx.instruments.waves;
    cx.instruments.waves += wave.table().map_or(0, |table| table.waves.len());
    if before <= MAX_WAVES && cx.instruments.waves > MAX_WAVES {
        let message = format!("the instruments have more than {MAX_WAVES} waves together");
        // Said once, and the rest is still counted, to tell how many are too many.
        cx.problems.push(Diagnostic::new(span, message));
    }
    cx.instruments.wave.push(wave.clone());
    Ok(())
}

fn instrument<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<Instrument> {
    let mut manner = Manner::default();
    let mut note = None;
    for setting in &group.settings {
        if setting.key.text == "note" {
            note = Some(own_note(cx, &setting.value)?);
        } else if !manner.set(cx, setting)? {
            return unknown(cx, setting, "`decay`, `slide`, `vibrato` and `note`");
        }
    }
    let mut made = Instrument {
        manner,
        note,
        fm: None,
        wave: None,
    };
    for part in &group.groups {
        match part.name.text.as_str() {
            "fm" => made.fm = Some(fm(cx, part)?),
            "wave" => made.wave = Some(wave(cx, part)?),
            _ => {
                return cx.error(
                    part.name.span,
                    "an instrument has an `fm` and a `wave` part",
                );
            }
        }
    }
    if made.fm.is_none() && made.wave.is_none() {
        return cx.error(
            group.name.span,
            "an instrument needs an `fm` or a `wave` part",
        );
    }
    Ok(made)
}

impl Manner {
    /// Takes a setting, or returns whether it is none of these.
    pub fn set<'a>(&mut self, cx: &mut Context<'a>, setting: &'a Setting) -> Checked<bool> {
        let name = setting.key.text.as_str();
        let Some(at) = settings::MANNER.iter().position(|f| f.name == name) else {
            return Ok(false);
        };
        let number = cx.number(&setting.value, &settings::MANNER[at])?;
        *[&mut self.decay, &mut self.slide, &mut self.vibrato][at] = number;
        Ok(true)
    }
}

fn own_note(cx: &mut Context<'_>, value: &Expr) -> Checked<u16> {
    let pitch = match &value.kind {
        ExprKind::Str(text) => sound::pitch(text),
        _ => None,
    };
    match pitch {
        Some(pitch) => Ok(pitch),
        None => cx.error(value.span, "this is one note, such as \"C2\""),
    }
}

fn unknown<T>(cx: &mut Context<'_>, setting: &Setting, known: &str) -> Checked<T> {
    let message = format!("there is no setting `{}`", setting.key.text);
    cx.error_help(setting.key.span, message, format!("there are {known}"))
}

/// The numbers of `fields`, in their order: what the settings say, or else the
/// defaults.
fn numbers<'a, const N: usize>(
    cx: &mut Context<'a>,
    settings: impl Iterator<Item = &'a Setting>,
    fields: &[Field; N],
) -> Checked<[i16; N]> {
    let mut numbers = fields.map(|field| field.default);
    for setting in settings {
        let name = setting.key.text.as_str();
        let Some(at) = fields.iter().position(|field| field.name == name) else {
            let known: Vec<String> = fields.iter().map(|f| format!("`{}`", f.name)).collect();
            return unknown(cx, setting, &known.join(", "));
        };
        numbers[at] = cx.number(&setting.value, &fields[at])?;
    }
    Ok(numbers)
}

/// Whether the settings say `noise: true`.
fn is_noise<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<bool> {
    match group.settings.iter().find(|s| s.key.text == "noise") {
        Some(setting) => {
            let noise = cx.eval(&setting.value, Type::Bool)? != 0;
            cx.literals.insert(setting.value.span, Literal::Bool(noise));
            Ok(noise)
        }
        None => Ok(false),
    }
}

fn others<'a>(group: &'a Group, but: &'static [&str]) -> impl Iterator<Item = &'a Setting> {
    let other = |setting: &&Setting| !but.contains(&setting.key.text.as_str());
    group.settings.iter().filter(other)
}

fn fm<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<FmInstrument> {
    if is_noise(cx, group)? {
        if group.settings.len() > 1 || !group.groups.is_empty() {
            return cx.error(group.name.span, "noise has no other settings here");
        }
        return Ok(FmInstrument::Noise);
    }
    let [algorithm, feedback] = numbers(cx, others(group, &["noise"]), &settings::FM)?;
    let mut operators = Vec::new();
    for part in &group.groups {
        if part.name.text != "operator" {
            return cx.error(part.name.span, "`fm` has only blocks named `operator`");
        }
        operators.push(operator(cx, part)?);
    }
    let Ok(operators) = <[Operator; 4]>::try_from(operators) else {
        return cx.error(group.name.span, "`fm` has four `operator` blocks");
    };
    Ok(FmInstrument::Patch(FmPatch {
        algorithm: algorithm as u8,
        feedback: feedback as u8,
        operators,
    }))
}

fn operator<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<Operator> {
    no_blocks(cx, group)?;
    let [
        attack,
        decay,
        sustain,
        fade,
        release,
        level,
        multiple,
        detune,
        scaling,
    ] = numbers(cx, group.settings.iter(), &settings::OPERATOR)?;
    Ok(Operator {
        attack: attack as u8,
        decay: decay as u8,
        sustain: sustain as u8,
        fade: fade as u8,
        release: release as u8,
        level: level as u8,
        multiple: multiple as u8,
        detune: detune as i8,
        scaling: scaling as u8,
    })
}

fn no_blocks(cx: &mut Context<'_>, group: &Group) -> Checked<()> {
    match group.groups.first() {
        Some(inner) => cx.error(inner.name.span, "there are no blocks here"),
        None => Ok(()),
    }
}

fn wave<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<WaveInstrument> {
    no_blocks(cx, group)?;
    let noise = is_noise(cx, group)?;
    if noise {
        let numbers = numbers(cx, others(group, &["noise"]), &settings::ENVELOPE)?;
        return Ok(WaveInstrument {
            envelope: envelope(numbers),
            source: WaveSource::Noise,
        });
    }
    let waves = harmonics(cx, group)?;
    let [attack, decay, sustain, fade, release, cycles, sweep, repeat] =
        numbers(cx, others(group, &["noise", "waves"]), &WAVE)?;
    if cycles == 3 {
        return cx.error(group.name.span, "`cycles` is 1, 2 or 4");
    }
    let Some(repeat_from) = waves.len().checked_sub(repeat as usize) else {
        return cx.error(group.name.span, "`repeat` is more than there are waves");
    };
    let source = WaveSource::Table(Wavetable {
        waves,
        cycles: cycles as u8,
        sweep: sweep as u8,
        repeat_from: repeat_from as u8,
    });
    Ok(WaveInstrument {
        envelope: envelope([attack, decay, sustain, fade, release]),
        source,
    })
}

/// The settings of a `wave` that is not noise.
const WAVE: [Field; 8] = {
    let [attack, decay, sustain, fade, release] = settings::ENVELOPE;
    let [cycles, sweep, repeat] = settings::SWEEP;
    [attack, decay, sustain, fade, release, cycles, sweep, repeat]
};

fn envelope(numbers: [i16; 5]) -> Envelope {
    let [attack, decay, sustain, fade, release] = numbers.map(|number| number as u8);
    Envelope {
        attack,
        decay,
        sustain,
        fade,
        release,
    }
}

/// The levels of the harmonics of each wave: `waves: "99 50 33 | 99 20"`.
fn harmonics(cx: &mut Context<'_>, group: &Group) -> Checked<Vec<Vec<u8>>> {
    let Some(setting) = group.settings.iter().find(|s| s.key.text == "waves") else {
        return cx.error(group.name.span, "`waves` is missing");
    };
    let span = setting.value.span;
    let ExprKind::Str(text) = &setting.value.kind else {
        return cx.error(span, "waves are written as a string");
    };
    let mut waves = Vec::new();
    for wave in text.split('|') {
        let mut levels = Vec::new();
        for word in wave.split_whitespace() {
            match word.parse().ok().filter(|level| *level <= MAX_LEVEL) {
                Some(level) => levels.push(level),
                None => {
                    let message = format!("`{word}` is not a level from 0 to {MAX_LEVEL}");
                    return cx.error(span, message);
                }
            }
        }
        if levels.len() > MAX_HARMONICS || levels.iter().all(|&level| level == 0) {
            let message = format!(
                "a wave has the levels of up to {MAX_HARMONICS} harmonics, not all of them 0"
            );
            return cx.error(span, message);
        }
        waves.push(levels);
    }
    if waves.len() > MAX_SWEEP {
        let message = format!("an instrument has at most {MAX_SWEEP} waves");
        return cx.error(span, message);
    }
    Ok(waves)
}
