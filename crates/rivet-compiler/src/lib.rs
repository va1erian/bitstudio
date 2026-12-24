//! Checks Rivet programs and lowers them to MIR.
//!
//! Everything that is particular to the language ends here: entities become
//! arrays with a component mask, queries become loops, events become calls,
//! and assets become constants. The library part of the language is
//! in `prelude`, compiled together with every program.

mod assets;
mod builtins;
mod collect;
mod context;
mod copies;
mod fold;
mod inline;
mod instruments;
mod listing;
mod lower;
mod program;
mod prune;
mod raster;
pub mod settings;
mod sound;
mod structs;
mod types;

use rivet_mir::{Program, Target};
use rivet_syntax::Diagnostic;

/// The words tools offer when completing code.
pub use builtins::{COMPLETIONS, Completion};
pub use instruments::MAX_USED as MAX_INSTRUMENTS;
pub use listing::{Literal, Sounds, Usage, sounds};
pub use sound::{DEFAULT as DEFAULT_INSTRUMENT, MAX_STEPS, MAX_TRACKS, SOUND_SPEED, pitch};

/// A source file.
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

/// Settings from the project's manifest.
#[derive(Clone, Debug)]
pub struct Options {
    /// The machine to compile for.
    pub target: Target,
    /// The game's title.
    pub title: String,
    /// How many entities can exist at once, at most [`MAX_ENTITIES`].
    pub entities: u16,
}

/// The largest [`Options::entities`]: more would not fit the consoles' memory
/// together with a few components.
pub const MAX_ENTITIES: u16 = 512;

/// The position of the prelude in [`Program::files`] and in [`Diagnostic`]
/// spans; the program's own files keep the positions they were given.
pub const PRELUDE_FILE: u16 = u16::MAX;

/// The declarations of the instruments that come with the language.
pub const INSTRUMENTS: &str = include_str!("prelude/instruments.rv");

/// The prelude is one source: its parts are apart only for the reader.
const PRELUDE: &str = concat!(
    include_str!("prelude/entities.rv"),
    include_str!("prelude/frames.rv"),
    include_str!("prelude/playfields.rv"),
    include_str!("prelude/letters.rv"),
    include_str!("prelude/screen.rv"),
    include_str!("prelude/raster.rv"),
    include_str!("prelude/numbers.rv"),
    include_str!("prelude/sound.rv"),
    include_str!("prelude/instruments.rv"),
    include_str!("prelude/canvas.rv"),
);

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
    let mut problems = Vec::new();
    let prelude = rivet_syntax::parse(PRELUDE_FILE, PRELUDE);
    debug_assert!(prelude.1.is_empty(), "{:?}", prelude.1);
    let mut trees = vec![prelude.0];
    for (index, source) in sources.iter().enumerate() {
        let (tree, found) = rivet_syntax::parse(index as u16, &source.text);
        trees.push(tree);
        problems.extend(found);
    }
    let program = program::lower(&trees, sources, files, options, &mut problems);
    problems.sort_by_key(|p| (p.span.file, p.span.start));
    problems.dedup();
    if problems.is_empty() {
        Ok(program)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests;
