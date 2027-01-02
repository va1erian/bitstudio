//! Checks Rivet programs and lowers them to MIR.
//!
//! Everything that is particular to the language ends here: entities become
//! arrays with a component mask, queries become loops, events become calls,
//! and assets become constants. The library part of the language is
//! in `prelude`, compiled together with every program.

mod assets;
mod builtins;
mod collect;
mod companies;
mod completions;
mod computed;
mod constants;
mod context;
mod copies;
mod debug;
mod declared;
mod figures;
mod fold;
mod forward;
mod functions;
mod growing;
mod inline;
mod instruments;
mod interface;
mod letter_use;
mod levels;
mod limits;
mod lines;
mod listing;
mod lower;
mod machines;
mod maps;
mod meshes;
mod nearest;
mod options;
mod parts;
mod pictures;
mod program;
mod prune;
mod raster;
mod recorded;
mod rows;
mod saved;
mod screens;
pub mod settings;
mod sound;
mod space;
mod spill;
mod struct_values;
mod structs;
mod tables;
mod testing;
mod texts;
mod things;
mod trees;
mod turns;
mod types;
mod unused;

use rivet_mir::debug::DebugInfo;
use rivet_mir::testing::Tests;
use rivet_mir::{Kind, Program};
use rivet_syntax::Diagnostic;
use serde::{Deserialize, Serialize};

use program::Extras;

/// The words tools offer when completing code, and what is behind them.
pub use builtins::object_method;
pub use completions::{COMPLETIONS, Completion};
pub use instruments::MAX_USED as MAX_INSTRUMENTS;
pub use listing::{Literal, Sounds, Usage, sounds};
pub use options::{Canvas, Font, Ink, Options, Rate};
pub use sound::{DEFAULT as DEFAULT_INSTRUMENT, MAX_STEPS, MAX_TRACKS, SOUND_SPEED, pitch};

/// Whether the source called `name` is a sound file, which holds `sound`,
/// `music` and `instrument` declarations, rather than code.
pub fn is_sound_file(name: &str) -> bool {
    name.ends_with(".snd")
}

/// A source file: code, or a sound file if its name says so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// The name shown in messages.
    pub name: String,
    /// The text.
    pub text: String,
}

/// Gives the compiler the files a program names, and other versions of its sources.
pub trait Files {
    /// Reads the file at `path`, relative to the project.
    ///
    /// # Errors
    ///
    /// A reason to show to the user.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;

    /// The file that this machine has in the place of `path`, for messages about it.
    fn version(&self, _path: &str) -> Option<String> {
        None
    }

    /// All versions of the source `name`, itself among them, if it has others for other
    /// machines. What the rest of the program uses must be the same in each, and as in the
    /// first.
    fn versions(&self, _name: &str) -> Vec<Source> {
        Vec::new()
    }

    /// Whether the program has both of these sources on some machine.
    fn together(&self, _one: &str, _other: &str) -> bool {
        true
    }
}

/// The largest [`Options::entities`]: more would not fit the consoles' memory
/// together with a few components.
pub const MAX_ENTITIES: u16 = 512;

/// The position of the prelude in [`Program::files`] and in [`Diagnostic`]
/// spans; the program's own files keep the positions they were given.
pub const PRELUDE_FILE: u16 = u16::MAX;

/// The file of a [`Diagnostic`] about the project's settings, which are not
/// among the sources.
pub const MANIFEST_FILE: u16 = u16::MAX - 1;

/// The declarations of the instruments that come with the language.
pub const INSTRUMENTS: &str = include_str!("prelude/instruments.snd");

/// The part of the prelude that only programs with tests have.
const TESTING: &str = include_str!("prelude/testing.rv");

macro_rules! prelude {
    ($text:ident, $parts:ident: $($name:literal),* $(,)?) => {
        /// The prelude is one source: its parts are apart only for the reader.
        const $text: &str = concat!($(include_str!(concat!("prelude/", $name))),*);

        const $parts: &[(&str, &str)] = &[$(($name, include_str!(concat!("prelude/", $name)))),*];
    };
}

prelude!(
    FLAT_PRELUDE, FLAT_PARTS:
    "components.rv",
    "entities.rv",
    "sprites.rv",
    "things.rv",
    "look.rv",
    "pads.rv",
    "frames.rv",
    "scripts.rv",
    "playfields.rv",
    "texts.rv",
    "letters.rv",
    "screen.rv",
    "raster.rv",
    "spotlight.rv",
    "numbers.rv",
    "sound.rv",
    "effects.rv",
    "canvas.rv",
    "save.rv",
    "saved.rv",
);

prelude!(
    SPACE_PRELUDE, SPACE_PARTS:
    "space/components.rv",
    "entities.rv",
    "pads.rv",
    "space/frames.rv",
    "space/vectors.rv",
    "space/stick.rv",
    "space/meshes.rv",
    "space/figures.rv",
    "space/parts.rv",
    "space/rooms.rv",
    "space/levels.rv",
    "space/lamps.rv",
    "things.rv",
    "space/look.rv",
    "space/touch.rv",
    "scripts.rv",
    "texts.rv",
    "space/screen.rv",
    "numbers.rv",
    "sound.rv",
    "space/sounds.rv",
    "save.rv",
    "saved.rv",
);

/// The prelude of a kind of project.
const fn prelude(kind: Kind) -> &'static str {
    match kind {
        Kind::Flat => FLAT_PRELUDE,
        Kind::Space => SPACE_PRELUDE,
    }
}

/// The files of the prelude of a kind of project, by name, for tools that show them.
pub const fn prelude_parts(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Flat => FLAT_PARTS,
        Kind::Space => SPACE_PARTS,
    }
}

/// Compiles a program.
///
/// # Errors
///
/// Every problem found, in source order.
pub fn compile(
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
) -> Result<Program, Vec<Diagnostic>> {
    build(sources, sources.len(), files, options, Extras::default())
}

/// Compiles a program for a debugger: it behaves the same, but has more lines
/// and a place of its own for each variable, and comes with their names.
///
/// # Errors
///
/// Those of [`compile`].
pub fn compile_debug(
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
) -> Result<(Program, DebugInfo), Vec<Diagnostic>> {
    let mut table = DebugInfo::default();
    let extras = Extras {
        table: Some(&mut table),
        ..Extras::default()
    };
    let program = build(sources, sources.len(), files, options, extras)?;
    Ok((program, table))
}

/// Compiles a program together with its tests, for a PC. `sources` are those of the
/// program and then, from `first_test` on, the files of tests. Beside what
/// [`compile_debug`] gives there are the tests.
///
/// # Errors
///
/// Those of [`compile`], and what is wrong with the tests.
pub fn compile_tests(
    sources: &[Source],
    first_test: usize,
    files: &dyn Files,
    options: &Options,
) -> Result<(Program, DebugInfo, Tests), Vec<Diagnostic>> {
    let (mut table, mut tests) = (DebugInfo::default(), Tests::default());
    let extras = Extras {
        table: Some(&mut table),
        tests: Some(&mut tests),
        warnings: None,
    };
    let program = build(sources, first_test, files, options, extras)?;
    Ok((program, table, tests))
}

/// What is no mistake in a program, but hardly meant, in source order.
#[derive(Debug, Default)]
pub struct Warnings {
    /// The functions, constants and variables that nothing uses. Those with a name that
    /// begins with `_` are left out. For the same sources they are the same whatever the
    /// target is.
    pub unused: Vec<Diagnostic>,
    /// Figures that are made to do a movement which their files do not have.
    pub unable: Vec<Diagnostic>,
}

/// The warnings about a program: neither the game with its maps nor its tests, which are the
/// `sources` from `first_test` on, use what is unused. Tests need a PC.
///
/// # Errors
///
/// Those of [`compile_tests`]: only a program without mistakes says what it uses.
pub fn warnings(
    sources: &[Source],
    first_test: usize,
    files: &dyn Files,
    options: &Options,
) -> Result<Warnings, Vec<Diagnostic>> {
    let (mut tests, mut warnings) = (Tests::default(), Warnings::default());
    let extras = Extras {
        table: None,
        tests: (first_test < sources.len()).then_some(&mut tests),
        warnings: Some(&mut warnings),
    };
    build(sources, first_test, files, options, extras)?;
    for found in [&mut warnings.unused, &mut warnings.unable] {
        found.sort_by(|a, b| a.at.cmp(&b.at));
        // Code that is lowered several times has its mistakes as often.
        found.dedup();
    }
    Ok(warnings)
}

fn build(
    sources: &[Source],
    first_test: usize,
    files: &dyn Files,
    options: &Options,
    extras: Extras<'_>,
) -> Result<Program, Vec<Diagnostic>> {
    let mut problems = Vec::new();
    let trees = trees::parse(options.target.kind(), sources, first_test, &mut problems);
    // With one name for two things, most of what is said after this would be about the wrong one.
    let clashes = testing::clashes(&trees);
    if !clashes.is_empty() {
        return Err(clashes);
    }
    let program = program::lower(&trees, sources, files, options, &mut problems, extras);
    problems.sort_by(|a, b| a.at.cmp(&b.at));
    problems.dedup();
    if problems.is_empty() {
        // A mistake of the compiler's, shown here and not by a backend.
        debug_assert_eq!(program.out_of_range(), None);
        Ok(program)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests;
