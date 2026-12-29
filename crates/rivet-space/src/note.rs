//! What a file has around its lines, so that an editor leaves alone what it does not change.

use crate::text::split_comment;

/// What only a person reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Note {
    /// The comments and blank lines above.
    pub above: Vec<String>,
    /// The line as it was read, with its comment.
    pub written: String,
    /// The line of the file, counted from 1; 0 for a new one.
    pub number: usize,
}

/// Adds the comments and blank lines that stand somewhere.
pub(crate) fn push(text: &mut String, lines: &[String]) {
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
}

impl Note {
    /// Adds the line: the old one if it says `the_same`, and otherwise a `new` one with the
    /// old comment.
    pub fn write(
        &self,
        text: &mut String,
        the_same: impl FnOnce(&str) -> bool,
        new: impl FnOnce() -> String,
    ) {
        push(text, &self.above);
        let (content, comment) = split_comment(&self.written);
        if the_same(content) {
            text.push_str(&self.written);
        } else {
            text.push_str(&new());
            text.push_str(comment);
        }
        text.push('\n');
    }
}
