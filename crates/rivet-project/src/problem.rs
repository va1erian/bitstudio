//! Problems of a project, with places that tools and people can use.

use crate::MANIFEST;
use rivet_compiler::{MANIFEST_FILE, Source};
use rivet_mir::Target;
use rivet_syntax::{Diagnostic, LineIndex, Site};
use std::fmt;
use std::ops::Range;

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
    /// The line of `end`.
    pub end_line: usize,
    /// The column of `end`.
    pub end_column: usize,
}

impl Place {
    /// The place of some bytes of a file with this text, whose `lines` are known.
    pub(crate) fn new(file: &str, text: &str, lines: &LineIndex, bytes: Range<usize>) -> Place {
        let position = |byte: usize| lines.position(text, u32::try_from(byte).unwrap_or(u32::MAX));
        let (line, column) = position(bytes.start);
        let (end_line, end_column) = position(bytes.end);
        Place {
            file: file.into(),
            start: bytes.start,
            end: bytes.end,
            line: line + 1,
            column: column + 1,
            end_line: end_line + 1,
            end_column: end_column + 1,
        }
    }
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

    /// A problem that the compiler found in `sources`, the lines of which are in `lines`.
    pub(crate) fn from_diagnostic(
        problem: Diagnostic,
        sources: &[Source],
        lines: &[LineIndex],
    ) -> Problem {
        let mut message = problem.message;
        let place = match problem.at {
            Site::Source(span) => {
                // The compiler knows no lines of the manifest, but it names
                // the key.
                if span.file == MANIFEST_FILE {
                    message = format!("{MANIFEST}: {message}");
                }
                let source = sources.iter().zip(lines).nth(usize::from(span.file));
                source.map(|(source, lines)| {
                    let bytes = span.start as usize..span.end as usize;
                    Place::new(&source.name, &source.text, lines, bytes)
                })
            }
            Site::File(at) => Some(Place {
                file: at.path,
                start: at.start as usize,
                end: at.end as usize,
                line: at.line,
                column: 1,
                end_line: at.line,
                end_column: at.width + 1,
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
