//! The lines of files that a program reads, for problems that are in them.

use rivet_syntax::{FileLine, Site};

use crate::context::Context;

/// Where the lines of a file are.
pub struct Lines {
    path: String,
    /// The first byte of each, the one past its last, and how many characters it has.
    ranges: Vec<(u32, u32, usize)>,
}

impl Lines {
    pub fn new(path: &str, text: &str) -> Lines {
        let mut start = 0;
        let range = |line: &str| {
            let from = start;
            start += line.len() as u32;
            let line = line.trim_end_matches(['\r', '\n']);
            (from, from + line.len() as u32, line.chars().count())
        };
        Lines {
            path: path.into(),
            ranges: text.split_inclusive('\n').map(range).collect(),
        }
    }

    /// The line with this number, counted from 1.
    pub fn at(&self, line: usize) -> FileLine {
        let range = self.ranges.get(line.wrapping_sub(1));
        let (start, end, width) = range.copied().unwrap_or_default();
        FileLine {
            path: self.path.clone(),
            line,
            start,
            end,
            width,
        }
    }
}

impl Context<'_> {
    /// Reports a problem at a line of a file.
    pub fn error_at(&mut self, at: FileLine, message: String) {
        let _ = self.error::<()>(rivet_syntax::Span::default(), message);
        self.place_problems(self.problems.len() - 1, &at);
    }

    /// Moves the problems from number `first` on to a line of a file.
    pub fn place_problems(&mut self, first: usize, at: &FileLine) {
        for problem in &mut self.problems[first..] {
            problem.at = Site::File(at.clone());
        }
    }
}
