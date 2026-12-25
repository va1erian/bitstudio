//! Where the lines of the built files are after the edits made since.

use super::breakpoints::Change;
use std::collections::HashMap;

/// For each edited file, where each of its lines, as they first were, is now.
#[derive(Debug, Default)]
pub struct Moves {
    files: HashMap<String, Vec<Option<usize>>>,
}

impl Moves {
    /// Follows a change of the text of `file` from `old` to `new`.
    pub fn edited(&mut self, file: &str, old: &str, new: &str) {
        if old == new {
            return;
        }
        let change = Change::between(old, new);
        let lines = self.files.entry(file.to_owned());
        let lines = lines.or_insert_with(|| (0..old.split('\n').count()).map(Some).collect());
        for line in lines {
            *line = line.and_then(|line| change.follow(line));
        }
    }

    /// Where line `line` of the file as it first was is now, counting from 1;
    /// none if it is gone.
    pub fn now(&self, file: &str, line: usize) -> Option<usize> {
        let Some(lines) = self.files.get(file) else {
            return Some(line);
        };
        let now = lines.get(line.checked_sub(1)?)?;
        now.map(|now| now + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_followed_through_several_edits() {
        let mut moves = Moves::default();
        assert_eq!(moves.now("a.rv", 2), Some(2));
        moves.edited("a.rv", "one\ntwo\nthree", "new\none\ntwo\nthree");
        moves.edited("a.rv", "new\none\ntwo\nthree", "new\none\ntwo\nmore\nthree");
        assert_eq!(moves.now("a.rv", 2), Some(3));
        assert_eq!(moves.now("a.rv", 3), Some(5));
        moves.edited(
            "a.rv",
            "new\none\ntwo\nmore\nthree",
            "new\none\nmore\nthree",
        );
        assert_eq!(moves.now("a.rv", 2), None);
        assert_eq!(moves.now("a.rv", 9), None);
    }
}
