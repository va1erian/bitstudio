//! Instruments: declarations checked and turned into what a program carries.
//!
//! An instrument is written for the FM chip of the Mega Drive, and the other
//! machines play it too, or it is a recording. With both, the Mega Drive plays the
//! first and the others the second. A program carries only those its
//! notes name, and for the consoles, which keep recordings as good as they are
//! heard, at which notes. Those that come with
//! the language are in `instruments.snd`; a program may use their names for its
//! own.

use std::collections::HashMap;

use rivet_mir::Target;
use rivet_mir::instruments::{FmPatch, MAX_RECORDINGS, NoteRange, Operator, Timbre};
use rivet_syntax::ast::{Expr, ExprKind, Group, Setting, SoundFile, SoundItem};
use rivet_syntax::{Diagnostic, Span};

use crate::Files;
use crate::context::{Checked, Context, Reported};
use crate::interface;
use crate::listing::{Literal, Usage};
use crate::recorded;
use crate::settings::{self, Field};
use crate::sound;
use crate::types::Type;

/// The most instruments that notes can use: their numbers are bytes, and the
/// Mega Drive's runtime has a use for the last.
pub const MAX_USED: usize = 255;

/// A checked declaration.
#[derive(Clone, Debug)]
pub struct Instrument {
    /// What tracks use unless they say otherwise.
    pub manner: Manner,
    /// The MIDI number of the note it has when `notes` name it.
    pub note: Option<u8>,
    timbre: Timbre,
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
    /// Those, as they are carried.
    pub carried: Vec<Timbre>,
    /// The notes each of them is struck at.
    pub ranges: Vec<Option<NoteRange>>,
}

impl Instruments<'_> {
    /// The note that `name` has in `notes`, if it is an instrument with one.
    pub fn note_of(&self, name: &str) -> Option<u8> {
        self.known.get(name)?.1.as_ref()?.note
    }

    /// Whether the one with this number is a recording that is played as it is.
    pub fn is_sample(&self, number: u8) -> bool {
        matches!(
            self.carried.get(usize::from(number)),
            Some(Timbre::Sample(_))
        )
    }

    /// Which of those in use is the instrument `name`, or one that is the same recording.
    fn numbered(&self, name: &str, timbre: &Timbre, target: Target) -> Option<usize> {
        // On a Mega Drive the notes of one could keep the other from being a drum.
        let shares = target != Target::MegaDrive && matches!(timbre, Timbre::Sample(_));
        let mut used = self.used.iter().zip(&self.carried);
        used.position(|(used, carried)| *used == name || shares && carried == timbre)
    }

    /// Whether there are any such recordings.
    pub fn has_samples(&self) -> bool {
        self.carried.iter().any(|t| matches!(t, Timbre::Sample(_)))
    }

    /// The names of the recordings that a Mega Drive plays as drums.
    pub fn drums(&self) -> impl Iterator<Item = &str> {
        let struck = self.carried.iter().zip(&self.ranges);
        let drums = self.used.iter().zip(struck).filter(|(_, (timbre, range))| {
            matches!((timbre, range), (Timbre::Sample(sample), Some(range)) if sample.is_drum(*range))
        });
        drums.map(|(name, _)| *name)
    }

    /// The room taken so far.
    pub fn usage(&self) -> Usage {
        let struck = self.carried.iter().zip(&self.ranges);
        let recordings = struck.filter_map(|(instrument, range)| match instrument {
            Timbre::Noise => None,
            Timbre::Patch(_) => Some((*range)?.parts().len()),
            // Recorded once, it plays any note.
            Timbre::Sample(_) => range.map(|_| 1),
        });
        Usage {
            instruments: self.used.len(),
            recordings: recordings.sum(),
        }
    }
}

/// Checks every declaration. The language's own come first in `trees`.
pub fn declare<'a>(cx: &mut Context<'a>, trees: &'a [SoundFile], files: &dyn Files) {
    for item in trees.iter().flat_map(|f| &f.items) {
        let SoundItem::Instrument(group) = item else {
            continue;
        };
        let name = &group.name;
        let instrument = instrument(cx, group, files).ok();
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
pub fn number(cx: &mut Context<'_>, span: Span, name: &str) -> Checked<(u16, Manner)> {
    let Some((name, (_, instrument))) = cx.instruments.known.get_key_value(name) else {
        if cx.is_missing(&interface::instrument(name), span) {
            return Err(Reported);
        }
        let help = "declare an `instrument`, or use one of the language's, such as `piano`";
        return cx.error_help(span, format!("there is no instrument `{name}`"), help);
    };
    let (name, Some(instrument)) = (*name, instrument) else {
        return Err(crate::context::Reported);
    };
    let manner = instrument.manner;
    if let Some(index) = cx.instruments.numbered(name, &instrument.timbre, cx.target) {
        return Ok((index as u16, manner));
    }
    let index = cx.instruments.used.len();
    if index >= MAX_USED {
        return cx.error(
            span,
            format!("a program has at most {MAX_USED} instruments"),
        );
    }
    let timbre = instrument.timbre.clone();
    cx.instruments.used.push(name);
    cx.instruments.carried.push(timbre);
    cx.instruments.ranges.push(None);
    Ok((index as u16, manner))
}

/// Notes that the instrument `number` is struck at these pitches in this manner, by what
/// is at `span`.
pub fn struck(
    cx: &mut Context<'_>,
    span: Span,
    (number, manner): (u16, Manner),
    pitches: impl Iterator<Item = u16>,
) {
    let bends = manner.slide != 0 || manner.vibrato != 0;
    let before = cx.instruments.usage().recordings;
    let range = &mut cx.instruments.ranges[usize::from(number)];
    for pitch in pitches {
        let mut struck = range.map_or(NoteRange::of(pitch), |range| range.with(pitch));
        struck.bends |= bends;
        *range = Some(struck);
    }
    let after = cx.instruments.usage().recordings;
    let full = before <= MAX_RECORDINGS && after > MAX_RECORDINGS;
    if full && cx.target == Target::Snes {
        let message = format!("the instruments need more than {MAX_RECORDINGS} recordings");
        let help = "there is one for each instrument and every two octaves it plays";
        // Said once, and the rest is still counted, to tell how many are too many.
        let problem = Diagnostic::new(span, message).help(help);
        cx.problems.push(problem);
    }
}

fn instrument<'a>(
    cx: &mut Context<'a>,
    group: &'a Group,
    files: &dyn Files,
) -> Checked<Instrument> {
    let mut manner = Manner::default();
    let mut note = None;
    for setting in &group.settings {
        if setting.key.text == "note" {
            note = Some(own_note(cx, &setting.value)?);
        } else if !manner.set(cx, setting)? {
            return unknown(cx, setting, "`decay`, `slide`, `vibrato` and `note`");
        }
    }
    let (mut chip, mut recording) = (None, None);
    for part in &group.groups {
        match part.name.text.as_str() {
            "fm" if chip.is_none() => chip = Some(fm(cx, part)?),
            "sample" if recording.is_none() => {
                recording = Some(Timbre::Sample(recorded::sample(cx, part, files)?));
            }
            _ => {
                let message = "an instrument has one `fm` part, one `sample` part, or both";
                let help = "with both, a Mega Drive plays `fm` and the others `sample`";
                return cx.error_help(part.name.span, message, help);
            }
        }
    }
    // A Mega Drive plays few recordings at a time, so there they have to be asked for by
    // leaving out the other part.
    let voice = match cx.target {
        Target::MegaDrive => chip.or(recording),
        _ => recording.or(chip),
    };
    let Some(timbre) = voice else {
        let message = "an instrument needs an `fm` or a `sample` part";
        return cx.error(group.name.span, message);
    };
    Ok(Instrument {
        manner,
        note,
        timbre,
    })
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

pub fn own_note(cx: &mut Context<'_>, value: &Expr) -> Checked<u8> {
    let note = match &value.kind {
        ExprKind::Str(text) => sound::midi(text),
        _ => None,
    };
    match note {
        Some(note) => Ok(note),
        None => cx.error(value.span, "this is one note, such as \"C2\""),
    }
}

pub fn unknown<T>(cx: &mut Context<'_>, setting: &Setting, known: &str) -> Checked<T> {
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

fn fm<'a>(cx: &mut Context<'a>, group: &'a Group) -> Checked<Timbre> {
    if is_noise(cx, group)? {
        if group.settings.len() > 1 || !group.groups.is_empty() {
            return cx.error(group.name.span, "noise has no other settings here");
        }
        return Ok(Timbre::Noise);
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
    Ok(Timbre::Patch(FmPatch {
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

pub fn no_blocks(cx: &mut Context<'_>, group: &Group) -> Checked<()> {
    match group.groups.first() {
        Some(inner) => cx.error(inner.name.span, "there are no blocks here"),
        None => Ok(()),
    }
}
