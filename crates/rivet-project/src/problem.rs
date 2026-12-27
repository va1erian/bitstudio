//! Problems of a project, with places that tools and people can use.

use crate::MANIFEST;
use rivet_compiler::{MANIFEST_FILE, Source};
use rivet_mir::Target;
use rivet_syntax::{Diagnostic, LineIndex, Site};
use std::fmt;

/// A place in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, relative to the project, with `/` between folders.
    pub file: String,
    /// The first byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
    /// The line of `start`, counting from 1.
    pub line: usize,
    /// The column of `start` in characters, counting from 1.
    pub column: usize,
}

/// Something that keeps a project from being built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Where it is, when that is known.
    pub place: Option<Place>,
    /// What is wrong.
    pub message: String,
    /// What to do about it.
    pub help: Option<String>,
}

impl Problem {
    /// A problem of the project as a whole.
    pub fn general(message: impl Into<String>) -> Problem {
        Problem {
            place: None,
            message: message.into(),
            help: None,
        }
    }

    /// Why the backend of `target` could not make the program.
    pub(crate) fn backend(target: Target, error: &dyn fmt::Display) -> Problem {
        Problem::general(format!("{}: {error}", target.title()))
    }

    pub(crate) fn from_diagnostic(problem: Diagnostic, sources: &[Source]) -> Problem {
        let mut message = problem.message;
        let place = match problem.at {
            Site::Source(span) => {
                // The compiler knows no lines of the manifest, but it names
                // the key.
                if span.file == MANIFEST_FILE {
                    message = format!("{MANIFEST}: {message}");
                }
                sources.get(usize::from(span.file)).map(|source| {
                    let lines = LineIndex::new(&source.text);
                    let (line, column) = lines.position(&source.text, span.start);
                    Place {
                        file: source.name.clone(),
                        start: span.start as usize,
                        end: span.end as usize,
                        line: line + 1,
                        column: column + 1,
                    }
                })
            }
            Site::File(at) => Some(Place {
                file: at.path,
                start: at.start as usize,
                end: at.end as usize,
                line: at.line,
                column: 1,
            }),
        };
        Problem {
            place,
            message,
            help: problem.help,
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(place) = &self.place {
            write!(f, "{}:{}:{}: ", place.file, place.line, place.column)?;
        }
        f.write_str(&self.message)?;
        match &self.help {
            Some(help) => write!(f, "\n    {help}"),
            None => Ok(()),
        }
    }
}
