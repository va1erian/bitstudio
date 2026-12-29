//! Programs with tests: what files of tests may hold, and the thread that a test runs in.
//!
//! A test runs beside the game and calls its functions, some of which wait. All locals have
//! fixed places, so the two must not share a function: the test has a copy of each that it
//! uses. What differs between the copies is only how one waits:
//!
//! | | in the game | in the test |
//! |---|---|---|
//! | `__turn` | a frame of the game | `__test_turn`, as a script: `script.running` is true |
//! | `__test_turn` | `__turn` | lets the game have a frame |
//!
//! `__turn` begins with the operation that `__test_turn` ends with, so the machine changes
//! from one to the other there.
//!
//! Around each call of a function of the game that waits, a test sets `script.running`, as
//! the same function finds it when it runs as a script.

use std::collections::HashSet;

use rivet_mir::testing::{Check, Side, Test, Tests};
use rivet_mir::{CmpOp, Expr, Func, FuncId, SourceLine, Stmt, Ty};
use rivet_syntax::ast::{Expr as Tree, ExprKind, File, Item, Name, SoundItem};
use rivet_syntax::{Diagnostic, LineIndex, Span};

use crate::context::{Checked, Context};
use crate::prune::{self, Renumbering};
use crate::trees::Trees;
use crate::turns::{global, prelude};
use crate::types::Type;
use crate::{PRELUDE_FILE, Source, collect, debug, declared};

/// The words that mean something in files of tests only. `wait` and `start`, which are part
/// of the language, are reserved everywhere.
const WORDS: [&str; 6] = ["expect", "press", "hold", "mash", "release", "shot"];

/// What the lowering knows of the tests of a program.
pub struct Testing {
    /// The first source that is a file of tests.
    first: usize,
    expected: Vec<Expected>,
}

/// An `expect`: where it is, and the sides of a comparison with their types.
pub struct Expected {
    at: Span,
    sides: Vec<(Span, Type)>,
}

impl Expected {
    /// `types` are those of the sides, if `what` is a comparison.
    pub fn new(what: &Tree, types: &[Type]) -> Expected {
        let spans = match &what.kind {
            ExprKind::Binary(_, a, b) => vec![a.span, b.span],
            _ => Vec::new(),
        };
        Expected {
            at: what.span,
            sides: spans.into_iter().zip(types.iter().copied()).collect(),
        }
    }
}

impl Testing {
    pub fn new(first: usize) -> Testing {
        Testing {
            first,
            expected: Vec::new(),
        }
    }
}

impl Context<'_> {
    /// Whether a position is in a file of tests.
    pub fn is_test(&self, at: Span) -> bool {
        self.is_test_file(at.file)
    }

    /// Whether a source is a file of tests.
    pub fn is_test_file(&self, file: u16) -> bool {
        let first = self.testing.as_ref().map(|testing| testing.first);
        first.is_some_and(|first| usize::from(file) >= first && file != PRELUDE_FILE)
    }

    /// Notes what a test expects, and gives its number.
    pub fn expected(&mut self, what: Expected) -> Checked<u16> {
        let at = what.at;
        let expected = self.testing.as_mut().map(|testing| &mut testing.expected);
        let number = expected.and_then(|expected| {
            let number = u16::try_from(expected.len()).ok()?;
            expected.push(what);
            Some(number)
        });
        number.map_or_else(|| self.error(at, "the tests expect too many things"), Ok)
    }
}

/// The declarations in files of tests with a name that the game has given already.
pub fn clashes(trees: &Trees) -> Vec<Diagnostic> {
    // The first tree is the prelude.
    let (game, tests) = trees.code.split_at(1 + trees.first_test);
    let code = game[1..].iter().flat_map(|file| &file.items);
    let sounds = trees.sounds[1..].iter().flat_map(|file| &file.items);
    let sounds = sounds.filter_map(|item| match item {
        SoundItem::Sound(group) | SoundItem::Music(group) => Some(&group.name),
        SoundItem::Instrument(_) => None,
    });
    let names = code.filter_map(declared_name).chain(sounds);
    let names: HashSet<&str> = names.map(|name| name.text.as_str()).collect();
    let own = tests.iter().flat_map(|file| &file.items);
    own.filter_map(declared_name)
        .filter(|name| names.contains(name.text.as_str()))
        .map(|name| {
            let message = format!("the game already has a `{}`", name.text);
            let help = "tests share the names of the game, so give this another one";
            Diagnostic::new(name.span, message).help(help)
        })
        .collect()
}

/// The name by which the rest of the program knows an item, if there is one.
fn declared_name(item: &Item) -> Option<&Name> {
    match item {
        Item::Let(variable) => Some(&variable.name),
        Item::Enum(name, _) | Item::Struct(name, _) => Some(name),
        Item::Function(function) => Some(&function.name),
        Item::System(..) | Item::Handler(..) | Item::Test(..) => None,
    }
}

/// Reports what a file of tests may not have: whatever would change the game that is tested.
pub fn items<'a>(cx: &mut Context<'a>, trees: &'a [File]) {
    let Some(first) = cx.testing.as_ref().map(|testing| testing.first) else {
        return;
    };
    let mut names: Vec<&str> = Vec::new();
    // The first tree is the prelude.
    for item in trees.iter().skip(1 + first).flat_map(|file| &file.items) {
        let (name, what) = match item {
            Item::Test(name, _) if names.contains(&name.text.as_str()) => {
                let message = format!("there is already a test \"{}\"", name.text);
                let _ = cx.error::<()>(name.span, message);
                continue;
            }
            Item::Test(name, _) => {
                names.push(&name.text);
                continue;
            }
            Item::Function(function) if WORDS.contains(&function.name.text.as_str()) => {
                let message = format!("`{}` is a word of tests", function.name.text);
                let _ = cx.error::<()>(function.name.span, message);
                continue;
            }
            Item::System(name, ..) => (name, "a system"),
            Item::Handler(name, ..) => (name, "`on`"),
            Item::Function(function) if function.body.is_none() => (&function.name, "an event"),
            Item::Function(function) if function.placed.is_some() => (&function.name, "`@place`"),
            _ => match declared::asset(item) {
                Some(asset) => (&asset.variable.name, "an asset"),
                None => continue,
            },
        };
        refuse(cx, name, what);
    }
}

fn refuse(cx: &mut Context<'_>, name: &Name, what: &str) {
    let message = format!("a file of tests cannot have {what}: it would change the game");
    let help = "it can have tests, functions, values and types";
    let _ = cx.error_help::<()>(name.span, message, help);
}

/// The making of the functions that the tests run.
pub struct Thread {
    turn: FuncId,
    step: FuncId,
    /// Makes `script.running` true.
    as_script: Stmt,
    /// Notes whether it is true because of the game.
    note_others: Stmt,
    /// Makes it again what it is without the test.
    as_before: Vec<Stmt>,
    /// What `__test_turn` does in a test.
    waits: Vec<Stmt>,
}

impl Thread {
    /// Makes `__test_turn` what it is in the game. `step` is `__turn`.
    pub fn new(cx: &Context<'_>, funcs: &mut [Func], step: FuncId) -> Thread {
        let turn = prelude(cx, "__test_turn");
        let game = vec![Stmt::Call(None, step, Vec::new())];
        let scripted = global(cx, "__scripted");
        let others = global(cx, "__test_others");
        let as_script = Stmt::SetGlobal(scripted, Expr::Const(1, Ty::U8));
        let waiting = Expr::Global(global(cx, "__waiting")).into();
        let none = Expr::Const(0, Ty::U16).into();
        let is_queued = Expr::Compare(CmpOp::Ne, Ty::U16, waiting, none);
        Thread {
            turn,
            step,
            note_others: Stmt::SetGlobal(others, Expr::Global(scripted)),
            as_before: vec![
                Stmt::SetGlobal(scripted, Expr::Global(others)),
                Stmt::If(is_queued, vec![as_script.clone()], Vec::new()),
            ],
            as_script,
            waits: std::mem::replace(&mut funcs[turn.index()].body, game),
        }
    }

    /// Adds a copy of every function, and returns those of the tests, in source order. What
    /// no test uses is pruned later.
    /// Those of the tests are from `first_test` on in `trees`.
    pub fn add(mut self, funcs: &mut Vec<Func>, trees: &[File], first_test: usize) -> Vec<FuncId> {
        let by = funcs.len() as u16;
        let mut copies = funcs.clone();
        copies[self.turn.index()].body = std::mem::take(&mut self.waits);
        copies[self.step.index()].body = vec![
            self.as_script.clone(),
            Stmt::Call(None, self.turn, Vec::new()),
            self.note_others.clone(),
            self.as_script.clone(),
        ];
        let count = |trees: &[File]| {
            let items = trees.iter().flat_map(|file| &file.items);
            items.filter(|item| collect::is_function(item)).count()
        };
        let own = count(&trees[..first_test])..count(trees);
        let mut of_game = prune::leading_to(&copies, self.step);
        of_game[own.clone()].fill(false);
        for test in &mut copies[own] {
            self.call_as_script(&mut test.body, &of_game);
        }
        for copy in &mut copies {
            prune::shift_calls(&mut copy.body, by);
        }
        funcs.extend(copies);
        let items = trees.iter().flat_map(|file| &file.items);
        let functions = items.filter(|item| collect::is_function(item)).enumerate();
        functions
            .filter(|(_, item)| matches!(item, Item::Test(..)))
            .map(|(index, _)| FuncId(index as u16 + by))
            .collect()
    }

    /// Puts what makes a script around the calls in `body` of the functions that `wait`.
    fn call_as_script(&self, body: &mut Vec<Stmt>, wait: &[bool]) {
        for mut stmt in std::mem::take(body) {
            match &mut stmt {
                Stmt::Call(_, id, _) if wait[id.index()] => {
                    body.extend([self.note_others.clone(), self.as_script.clone(), stmt]);
                    body.extend(self.as_before.iter().cloned());
                    continue;
                }
                Stmt::If(_, then, other) => {
                    self.call_as_script(then, wait);
                    self.call_as_script(other, wait);
                }
                Stmt::Loop { body, step, .. } => {
                    self.call_as_script(body, wait);
                    self.call_as_script(step, wait);
                }
                _ => {}
            }
            body.push(stmt);
        }
    }
}

/// What a runner has to know of the tests, whose functions are `roots`.
pub fn assemble(
    cx: &Context<'_>,
    trees: &[File],
    sources: &[Source],
    lines: &[LineIndex],
    roots: &[FuncId],
    numbers: &Renumbering,
) -> Tests {
    let line = |at: Span| SourceLine {
        file: at.file,
        line: lines
            .get(usize::from(at.file))
            .map_or(0, |index| index.line(at.start) as u32 + 1),
    };
    let names = trees.iter().flat_map(|file| &file.items);
    let names = names.filter_map(|item| match item {
        Item::Test(name, _) => Some(name),
        _ => None,
    });
    let tests = names.zip(roots).filter_map(|(name, root)| {
        Some(Test {
            name: name.text.clone(),
            at: line(name.span),
            func: FuncId(numbers.func(root.index())?),
        })
    });
    let expected = cx.testing.iter().flat_map(|testing| &testing.expected);
    let checks = expected.map(|what| Check {
        at: line(what.at),
        text: written(sources, what.at),
        sides: what
            .sides
            .iter()
            .map(|(at, ty)| Side {
                text: written(sources, *at),
                kind: debug::kind(*ty),
                parts: if *ty == Type::Vec { 3 } else { 1 },
            })
            .collect(),
    });
    Tests {
        tests: tests.collect(),
        checks: checks.collect(),
        texts: cx.texts.by_value(),
    }
}

/// What is written at a position, on one line.
fn written(sources: &[Source], at: Span) -> String {
    let source = sources.get(usize::from(at.file));
    let text = source.and_then(|s| s.text.get(at.start as usize..at.end as usize));
    let words = text.unwrap_or_default().split_whitespace();
    words.collect::<Vec<_>>().join(" ")
}
