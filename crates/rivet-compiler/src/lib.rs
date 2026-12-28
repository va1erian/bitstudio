//! Checks Rivet programs and lowers them to MIR.
//!
//! Everything that is particular to the language ends here: entities become
//! arrays with a component mask, queries become loops, events become calls,
//! and assets become constants. The library part of the language is
//! in `prelude`, compiled together with every program.

mod assets;
mod builtins;
mod collect;
mod constants;
mod context;
mod copies;
mod debug;
mod declared;
mod figures;
mod fold;
mod functions;
mod growing;
mod inline;
mod instruments;
mod letter_use;
mod levels;
mod limits;
mod lines;
mod listing;
mod lower;
mod maps;
mod meshes;
mod options;
mod parts;
mod program;
mod prune;
mod raster;
mod recorded;
mod screens;
pub mod settings;
mod sound;
mod space;
mod spill;
mod structs;
mod tables;
mod texts;
mod things;
mod trees;
mod types;

use rivet_mir::debug::DebugInfo;
use rivet_mir::{Kind, Program};
use rivet_syntax::Diagnostic;

/// The words tools offer when completing code, and what is behind them.
pub use builtins::{COMPLETIONS, Completion, object_method};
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The name shown in messages.
    pub name: String,
    /// The text.
    pub text: String,
}

/// Gives the compiler the files a program names.
pub trait Files {
    /// Reads the file at `path`, relative to the project.
    ///
    /// # Errors
    ///
    /// A reason to show to the user.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;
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
    "numbers.rv",
    "sound.rv",
    "effects.rv",
    "canvas.rv",
    "save.rv",
);

prelude!(
    SPACE_PRELUDE, SPACE_PARTS:
    "space/components.rv",
    "entities.rv",
    "pads.rv",
    "space/frames.rv",
    "space/vectors.rv",
    "space/meshes.rv",
    "space/figures.rv",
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
    build(sources, files, options, None)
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
    let program = build(sources, files, options, Some(&mut table))?;
    Ok((program, table))
}

fn build(
    sources: &[Source],
    files: &dyn Files,
    options: &Options,
    table: Option<&mut DebugInfo>,
) -> Result<Program, Vec<Diagnostic>> {
    let mut problems = Vec::new();
    let trees = trees::parse(options.target.kind(), sources, &mut problems);
    let program = program::lower(&trees, sources, files, options, &mut problems, table);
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
