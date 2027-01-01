//! What tools need to know about the sounds of a program that may have
//! mistakes elsewhere, without compiling the rest of it.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::fmt;

use rivet_mir::{Kind, Target};
use rivet_syntax::ast::SoundFile;
use rivet_syntax::{Diagnostic, Span};

use crate::trees::{self, Trees};
use crate::{Files, Font, Options, PRELUDE_FILE, Source, collect, program};

/// What the value of a setting comes to. Printed, it can stand in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Literal {
    /// A number.
    Number(i16),
    /// `true` or `false`.
    Bool(bool),
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Number(number) => number.fmt(f),
            Literal::Bool(value) => value.fmt(f),
        }
    }
}

/// How much room the instruments that a program plays take. More than
/// [`MAX_INSTRUMENTS`](crate::MAX_INSTRUMENTS) or
/// [`MAX_RECORDINGS`](rivet_mir::instruments::MAX_RECORDINGS) is a problem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// How many there are.
    pub instruments: usize,
    /// The recordings a Super Nintendo needs of them.
    pub recordings: usize,
}

/// The sounds, songs and instruments of a program.
#[derive(Clone, Debug)]
pub struct Sounds {
    /// The sources' sound trees, in their order: those of code are empty.
    pub files: Vec<SoundFile>,
    /// What each setting that is a number or a truth value comes to, by the
    /// position of its value. Those with a mistake are not there.
    pub literals: HashMap<Span, Literal>,
    /// What is wrong with the syntax, the constants and the sounds, and for
    /// which machine: the Super Nintendo has room for fewer instruments.
    pub problems: Vec<(Target, Diagnostic)>,
    /// The most that any machine needs for them.
    pub usage: Usage,
    /// The names of the recorded instruments that a Mega Drive plays as drums, beside
    /// another recording (`rivet_mir::instruments::Sample::is_drum`).
    pub drums: BTreeSet<String>,
}

/// Checks the instruments, sounds and songs of a program for every machine of a kind of
/// projects. `files` are the recordings.
pub fn sounds(kind: Kind, sources: &[Source], files: &dyn Files) -> Sounds {
    let mut wrong = Vec::new();
    let mut trees = trees::parse(kind, sources, sources.len(), &mut wrong);
    let mut literals = HashMap::new();
    let mut problems = Vec::new();
    let mut usage = Usage::default();
    let mut drums = BTreeSet::new();
    for &target in kind.targets() {
        let mut found = wrong.clone();
        let (numbers, used, struck) = checked(&trees, files, target, &mut found);
        literals.extend(numbers);
        drums.extend(struck);
        usage.instruments = usage.instruments.max(used.instruments);
        usage.recordings = usage.recordings.max(used.recordings);
        problems.extend(found.into_iter().map(|problem| (target, problem)));
    }
    literals.retain(|span, _| span.file != PRELUDE_FILE);
    Sounds {
        files: trees.sounds.split_off(1),
        literals,
        problems,
        usage,
        drums,
    }
}

fn checked(
    trees: &Trees,
    files: &dyn Files,
    target: Target,
    problems: &mut Vec<Diagnostic>,
) -> (HashMap<Span, Literal>, Usage, Vec<String>) {
    let options = Options {
        target,
        title: String::new(),
        entities: 1,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    let mut cx = program::context(&options, problems);
    collect::types(&mut cx, &trees.code);
    collect::mentioned(&mut cx, &trees.code);
    program::sounds(&mut cx, &trees.sounds, files);
    let usage = cx.instruments.usage();
    let drums = cx.instruments.drums().map(str::to_owned).collect();
    (std::mem::take(&mut cx.literals), usage, drums)
}
