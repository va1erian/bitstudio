//! What tools need to know about the sounds of a program that may have
//! mistakes elsewhere, without compiling the rest of it.

use std::collections::HashMap;
use std::fmt;

use rivet_mir::Target;
use rivet_syntax::ast::File;
use rivet_syntax::{Diagnostic, Span};

use crate::{Font, Options, PRELUDE, PRELUDE_FILE, Source, collect, program};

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// How many there are.
    pub instruments: usize,
    /// The recordings a Super Nintendo needs of them.
    pub recordings: usize,
}

/// The sounds, songs and instruments of a program.
#[derive(Clone, Debug)]
pub struct Sounds {
    /// The sources' trees, in their order.
    pub files: Vec<File>,
    /// What each setting that is a number or a truth value comes to, by the
    /// position of its value. Those with a mistake are not there.
    pub literals: HashMap<Span, Literal>,
    /// What is wrong with the syntax, the constants and the sounds, and for
    /// which machine: the Super Nintendo has room for fewer instruments.
    pub problems: Vec<(Target, Diagnostic)>,
    /// The most that any machine needs for them.
    pub usage: Usage,
}

/// Checks the instruments, sounds and songs of a program for every machine.
pub fn sounds(sources: &[Source]) -> Sounds {
    let mut trees = vec![rivet_syntax::parse(PRELUDE_FILE, PRELUDE).0];
    let mut wrong = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let (tree, found) = rivet_syntax::parse(index as u16, &source.text);
        trees.push(tree);
        wrong.extend(found);
    }
    let mut literals = HashMap::new();
    let mut problems = Vec::new();
    let mut usage = Usage::default();
    for target in Target::ALL {
        let mut found = wrong.clone();
        let (numbers, used) = checked(&trees, target, &mut found);
        literals.extend(numbers);
        usage.instruments = usage.instruments.max(used.instruments);
        usage.recordings = usage.recordings.max(used.recordings);
        problems.extend(found.into_iter().map(|problem| (target, problem)));
    }
    literals.retain(|span, _| span.file != PRELUDE_FILE);
    Sounds {
        files: trees.split_off(1),
        literals,
        problems,
        usage,
    }
}

fn checked(
    trees: &[File],
    target: Target,
    problems: &mut Vec<Diagnostic>,
) -> (HashMap<Span, Literal>, Usage) {
    let options = Options {
        target,
        title: String::new(),
        entities: 1,
        font: Font::default(),
        canvas: None,
    };
    let mut cx = program::context(&options, problems);
    collect::types(&mut cx, trees);
    program::sounds(&mut cx, trees);
    let usage = cx.instruments.usage();
    (std::mem::take(&mut cx.literals), usage)
}
