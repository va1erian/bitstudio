//! Positions and problem reports.

/// A range of bytes in one source file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    /// The file's position in the list of sources.
    pub file: u16,
    /// The first byte.
    pub start: u32,
    /// One past the last byte.
    pub end: u32,
}

impl Span {
    /// The range from the start of `self` to the end of `other`.
    pub fn to(self, other: Span) -> Span {
        Span {
            end: other.end.max(self.start),
            ..self
        }
    }
}

/// A line of a file that is no source, such as a map.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileLine {
    /// The path, as the program names the file.
    pub path: String,
    /// The line, counting from 1.
    pub line: usize,
    /// The first byte of the line in the file.
    pub start: u32,
    /// One past its last byte, without the line end.
    pub end: u32,
    /// How many characters it has, without the line end.
    pub width: usize,
}

/// Where a problem is. Those in sources sort before those in other files.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Site {
    /// In the program's sources.
    Source(Span),
    /// In a file the program reads.
    File(FileLine),
}

impl Site {
    /// The place in the sources, for a problem that is there.
    pub fn span(&self) -> Option<Span> {
        match self {
            Site::Source(span) => Some(*span),
            Site::File(_) => None,
        }
    }
}

/// A problem found in a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Where it is.
    pub at: Site,
    /// What is wrong, as one sentence without a final dot.
    pub message: String,
    /// What to do about it.
    pub help: Option<String>,
}

impl Diagnostic {
    /// A problem at `span`.
    pub fn new(span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            at: Site::Source(span),
            message: message.into(),
            help: None,
        }
    }

    /// Adds advice.
    pub fn help(mut self, help: impl Into<String>) -> Diagnostic {
        self.help = Some(help.into());
        self
    }
}

/// Finds lines and columns in a text.
#[derive(Clone, Debug)]
pub struct LineIndex {
    starts: Vec<u32>,
}

impl LineIndex {
    /// Scans `text` for line starts.
    pub fn new(text: &str) -> LineIndex {
        let after_breaks = text.bytes().enumerate().filter(|(_, b)| *b == b'\n');
        let starts = std::iter::once(0)
            .chain(after_breaks.map(|(i, _)| i as u32 + 1))
            .collect();
        LineIndex { starts }
    }

    /// The 0-based line holding the byte `offset`.
    pub fn line(&self, offset: u32) -> usize {
        self.starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
    }

    /// The 0-based line and the column in characters of the byte `offset`.
    pub fn position(&self, text: &str, offset: u32) -> (usize, usize) {
        let line = self.line(offset);
        let before = text.get(self.starts[line] as usize..offset as usize);
        (line, before.map_or(0, |s| s.chars().count()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_characters() {
        let text = "ab\né = 1\n";
        let index = LineIndex::new(text);
        assert_eq!(index.position(text, 0), (0, 0));
        assert_eq!(index.position(text, 3), (1, 0));
        assert_eq!(index.position(text, 6), (1, 2));
        assert_eq!(index.position(text, text.len() as u32), (2, 0));
    }
}
