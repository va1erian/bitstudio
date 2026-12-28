//! The syntax trees of a program.

use rivet_mir::Kind;
use rivet_syntax::Diagnostic;
use rivet_syntax::ast::{File, SoundFile};

use crate::{INSTRUMENTS, PRELUDE_FILE, Source, TESTING, is_sound_file, prelude};

/// The language's own declarations first, then one tree of each kind for every
/// source, in their order: the one of the kind that a source is not is empty.
/// So the number of a tree is the same in both.
pub struct Trees {
    /// The code.
    pub code: Vec<File>,
    /// The sound files. Their declarations are processed in this order, which
    /// gives instruments their numbers.
    pub sounds: Vec<SoundFile>,
    /// The first source that is a file of tests: those after it are too.
    pub first_test: usize,
}

/// Parses the prelude of a kind of project and `sources`, of which those from `first_test`
/// on are files of tests, and adds what is wrong with the syntax of
/// those to `problems`.
pub fn parse(
    kind: Kind,
    sources: &[Source],
    first_test: usize,
    problems: &mut Vec<Diagnostic>,
) -> Trees {
    let code = if first_test < sources.len() {
        let text = [prelude(kind), TESTING].concat();
        rivet_syntax::parse(PRELUDE_FILE, &text)
    } else {
        rivet_syntax::parse(PRELUDE_FILE, prelude(kind))
    };
    let sounds = rivet_syntax::parse_sounds(PRELUDE_FILE, INSTRUMENTS);
    debug_assert!(code.1.is_empty(), "{:?}", code.1);
    debug_assert!(sounds.1.is_empty(), "{:?}", sounds.1);
    let mut trees = Trees {
        code: vec![code.0],
        sounds: vec![sounds.0],
        first_test,
    };
    for (index, source) in sources.iter().enumerate() {
        let file = index as u16;
        let (mut code, mut sounds) = (File::default(), SoundFile::default());
        if is_sound_file(&source.name) {
            let (tree, found) = rivet_syntax::parse_sounds(file, &source.text);
            sounds = tree;
            problems.extend(found);
        } else {
            let parse = if index < first_test {
                rivet_syntax::parse
            } else {
                rivet_syntax::parse_tests
            };
            let (tree, found) = parse(file, &source.text);
            code = tree;
            problems.extend(found);
        }
        trees.code.push(code);
        trees.sounds.push(sounds);
    }
    trees
}
