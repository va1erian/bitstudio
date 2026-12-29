//! Runs the tests of a program, each on a machine of its own.

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;

use rivet_machine::{Machine, MachineError};
use rivet_mir::Program;
use rivet_mir::debug::{AssetKind, DebugInfo, Kind};
use rivet_mir::testing::{Side, Test, Tests};

use super::image::{DebugImage, build_debug};
use super::lookout::{Lookout, known};
use super::path::Path;
use super::value::text;
use super::view::View;
use crate::compile::BuildError;
use crate::machine::{DEFAULT_BUDGET, Output, PcMachine, Stop};
use crate::vm::Thread;

/// The most lines that a report has. The last ones tell the most about a failure.
const MAX_NOTES: usize = 10_000;

/// A compiled program with its tests. Any number of them can run at the same time.
#[derive(Clone, Debug)]
pub struct TestImage {
    program: DebugImage,
    tests: Tests,
}

/// Compiles a program with tests for the PC.
///
/// # Errors
///
/// When [`build_debug`] would fail, or `tests` does not fit the program.
pub fn build_tests(
    program: &Program,
    info: DebugInfo,
    tests: Tests,
) -> Result<TestImage, BuildError> {
    let image = build_debug(program, info)?;
    let fits = |test: &Test| image.table.entry(test.func.index()).is_some();
    if !tests.tests.iter().all(fits) {
        return Err(BuildError("a test has no function".into()));
    }
    Ok(TestImage {
        program: image,
        tests,
    })
}

/// How tests are run.
#[derive(Clone, Debug)]
pub struct TestOptions {
    /// The frames after which a test that has not ended fails.
    pub frames: u32,
    /// The instructions that the game or the test may run in one frame.
    pub budget: u32,
    /// The values to tell whenever they change.
    pub watch: Vec<Path>,
}

impl Default for TestOptions {
    /// Ten minutes of play, and nothing to watch.
    fn default() -> TestOptions {
        TestOptions {
            frames: 36_000,
            budget: DEFAULT_BUDGET,
            watch: Vec::new(),
        }
    }
}

/// A picture that a test asked for with `shot`.
#[derive(Clone, Copy, Debug)]
pub struct Shot<'a> {
    /// Where its upper left corner belongs, as the test says.
    pub at: (i32, i32),
    /// Its width and height.
    pub size: (u32, u32),
    /// `width * height` RGBA pixels, row by row.
    pub pixels: &'a [u8],
}

/// What becomes of the pictures.
type Viewer<'v> = Option<&'v mut dyn FnMut(Shot<'_>)>;

/// What became of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// What the test says that holds.
    pub name: String,
    /// How many frames passed.
    pub frames: u32,
    /// Why it failed, if it did.
    pub failure: Option<Failure>,
    /// What was logged and watched, the last ten thousand lines of it.
    pub notes: Vec<Note>,
    /// How many earlier lines are not among the notes.
    pub left_out: usize,
}

/// A line that a run noted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// How many frames had passed.
    pub frame: u32,
    /// A value that the game logged, or a watched one.
    pub text: String,
}

/// Why a test failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// What went wrong, beginning with its place where that is known.
    pub message: String,
    /// The sides of a comparison that does not hold.
    pub sides: Vec<String>,
    /// The calls that lead there, the innermost first, as `file:line`.
    pub calls: Vec<String>,
}

impl fmt::Display for Report {
    /// The report as people read it, on several lines, the last without its end.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verdict = if self.failure.is_some() {
            "FAILED"
        } else {
            "ok    "
        };
        write!(f, "{verdict} {} ({} frames)", self.name, self.frames)?;
        if self.left_out > 0 {
            write!(f, "\n    ({} earlier lines are left out)", self.left_out)?;
        }
        for note in &self.notes {
            write!(f, "\n    frame {}: {}", note.frame, note.text)?;
        }
        let Some(failure) = &self.failure else {
            return Ok(());
        };
        write!(f, "\n    {}", failure.message)?;
        for (side, name) in failure.sides.iter().zip(["left: ", "right:"]) {
            write!(f, "\n        {name} {side}")?;
        }
        for call in &failure.calls {
            write!(f, "\n        called from {call}")?;
        }
        write!(f, "\n        in frame {}", self.frames)
    }
}

impl TestImage {
    /// The tests, in source order.
    pub fn tests(&self) -> &[Test] {
        &self.tests.tests
    }

    /// Whether a value can be watched.
    ///
    /// # Errors
    ///
    /// When there can never be one at `path`.
    pub fn watches(&self, path: &Path) -> Result<(), String> {
        let memory = self.program.image.initial_memory();
        let view = View {
            table: &self.program.table,
            memory: &memory,
        };
        known(view, path)
    }

    /// Runs one of [`TestImage::tests`] in a new game, until it ends or fails.
    pub fn run(&self, test: &Test, options: &TestOptions) -> Report {
        self.run_for(test, options, None)
    }

    /// The same, but every frame is drawn, and `see` gets the pictures that the test asks for.
    pub fn run_seen(
        &self,
        test: &Test,
        options: &TestOptions,
        see: &mut dyn FnMut(Shot<'_>),
    ) -> Report {
        self.run_for(test, options, Some(see))
    }

    fn run_for(&self, test: &Test, options: &TestOptions, viewer: Viewer<'_>) -> Report {
        let entry = self.program.table.entry(test.func.index());
        let mut machine = PcMachine::new(Arc::clone(&self.program.image));
        machine.set_budget(options.budget);
        let mut run = Run {
            image: self,
            machine,
            viewer,
            waiting: Thread::at(entry.unwrap_or(u32::MAX)),
            values: Vec::new(),
            lookout: Lookout::new(&options.watch),
            notes: VecDeque::new(),
            left_out: 0,
            frame: 0,
        };
        let failure = run.play_out(options.frames).err();
        run.note();
        Report {
            name: test.name.clone(),
            frames: run.frame,
            failure,
            notes: run.notes.into(),
            left_out: run.left_out,
        }
    }

    /// A side of a comparison: what is written, and its value unless that says it already.
    fn side(&self, side: &Side, values: &[i32]) -> String {
        let shown = |raw: &i32| match (side.kind, self.tests.texts.get(raw)) {
            (Kind::Asset(AssetKind::Text), Some(words)) => format!("\"{words}\""),
            _ => text(&self.program.table, side.kind, *raw),
        };
        let parts: Vec<String> = values.iter().map(shown).collect();
        let value = match &parts[..] {
            [one] => one.clone(),
            parts => format!("vec({})", parts.join(", ")),
        };
        if side.text == value {
            value
        } else {
            format!("{} = {value}", side.text)
        }
    }
}

/// A test that runs.
struct Run<'i, 'v> {
    image: &'i TestImage,
    machine: PcMachine,
    /// Without one, no frame is drawn.
    viewer: Viewer<'v>,
    /// The test while the game runs, and the game while the test does.
    waiting: Thread,
    /// What the check that fails has to show, or where the picture belongs.
    values: Vec<i32>,
    lookout: Lookout,
    notes: VecDeque<Note>,
    left_out: usize,
    frame: u32,
}

impl Run<'_, '_> {
    fn play_out(&mut self, most: u32) -> Result<(), Failure> {
        loop {
            // The game runs up to its next frame, and waits there.
            if self.go_on("the game stopped")? == Stop::Returned {
                return Err(self.failure("the game ended".into(), Vec::new()));
            }
            // A script of the test runs in the game, and may ask for one too.
            self.take_shot();
            self.note();
            self.machine.switch(&mut self.waiting);
            match self.go_on("the test stopped")? {
                Stop::Turn(_) if self.frame == most => {
                    let message = format!(
                        "the test did not end within {most} frames (does it wait for \
                         something that never happens?)"
                    );
                    return Err(self.failure(message, Vec::new()));
                }
                Stop::Turn(pads) => {
                    self.take_shot();
                    self.machine.set_pads(pads);
                }
                Stop::Returned | Stop::Failed(_) => return Ok(()),
            }
            self.machine.switch(&mut self.waiting);
            self.frame += 1;
        }
    }

    /// Hands over the picture of the frame before, if the thread has just said where it belongs.
    fn take_shot(&mut self) {
        let (Some(see), &[x, y]) = (&mut self.viewer, &self.values[..]) else {
            return;
        };
        see(Shot {
            at: (x, y),
            size: self.machine.size(),
            pixels: self.machine.picture(),
        });
    }

    /// Runs the current thread until it waits or ends.
    fn go_on(&mut self, stopped: &str) -> Result<Stop, Failure> {
        self.values.clear();
        let output = match self.viewer {
            Some(_) => Output::Silent,
            None => Output::Unseen,
        };
        match self.machine.run_thread(&mut self.values, output) {
            Ok(Stop::Failed(number)) => Err(self.unexpected(number)),
            Ok(stop) => Ok(stop),
            Err(MachineError(message)) => {
                Err(self.failure(format!("{stopped}: {message}"), Vec::new()))
            }
        }
    }

    /// The failure of a check.
    fn unexpected(&self, number: u16) -> Failure {
        let Some(check) = self.image.tests.checks.get(usize::from(number)) else {
            return self.failure(format!("there is no check {number}"), Vec::new());
        };
        let mut values = &self.values[..];
        let sides = check.sides.iter().map(|side| {
            let (own, rest) = values.split_at(side.parts.min(values.len()));
            values = rest;
            self.image.side(side, own)
        });
        let sides = sides.collect();
        let file = self
            .image
            .program
            .table
            .files
            .get(usize::from(check.at.file));
        let file = file.map_or("?", String::as_str);
        let message = format!("{file}:{}: expect({})", check.at.line, check.text);
        self.failure(message, sides)
    }

    /// A failure where the current thread is. The message begins with the innermost line, or
    /// has it after what stopped.
    fn failure(&self, message: String, sides: Vec<String>) -> Failure {
        let mut calls: Vec<String> = self.machine.trace().collect();
        calls.dedup();
        if calls
            .first()
            .is_some_and(|first| message.contains(&format!("{first}:")))
        {
            calls.remove(0);
        }
        Failure {
            message,
            sides,
            calls,
        }
    }

    /// Notes what was logged since the last time, and the watched values that changed.
    fn note(&mut self) {
        let mut lines = self.machine.take_log();
        lines = lines
            .into_iter()
            .map(|line| format!("log {line}"))
            .collect();
        let view = View {
            table: &self.image.program.table,
            memory: &self.machine.vm().memory,
        };
        lines.extend(self.lookout.look(view));
        let frame = self.frame;
        let notes = lines.into_iter().map(|text| Note { frame, text });
        self.notes.extend(notes);
        let over = self.notes.len().saturating_sub(MAX_NOTES);
        self.notes.drain(..over);
        self.left_out += over;
    }
}
