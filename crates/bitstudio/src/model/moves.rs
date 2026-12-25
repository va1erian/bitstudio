//! Where the lines of the built files are after the edits and renames made
//! since.

use super::breakpoints::{Change, renamed_name};
use std::collections::HashMap;

/// What the files are called now, and for each edited one where each of its
/// lines, as they first were, is now. Files are asked for by their first names.
#[derive(Debug, Default)]
pub struct Moves {
    files: HashMap<String, Vec<Option<usize>>>,
    /// Every rename made, of a file or a folder, oldest first.
    renames: Vec<(String, String)>,
}

impl Moves {
    /// Notes that the file or folder `from` is now called `to`.
    pub fn renamed(&mut self, from: &str, to: &str) {
        self.renames.push((from.to_owned(), to.to_owned()));
    }

    /// What the file first called `file` is called now.
    pub fn name(&self, file: &str) -> String {
        let renames = self.renames.iter();
        renames.fold(file.to_owned(), |name, (from, to)| {
            renamed_name(&name, from, to).unwrap_or(name)
        })
    }

    /// The first name of the file now called `name`; none for one that has
    /// taken the name another had.
    fn first_name(&self, name: &str) -> Option<String> {
        let renames = self.renames.iter().rev();
        let first = renames.fold(name.to_owned(), |name, (from, to)| {
            renamed_name(&name, to, from).unwrap_or(name)
        });
        (self.name(&first) == name).then_some(first)
    }

    /// Follows a change of the text of the file now called `name` from `old` to
    /// `new`.
    pub fn edited(&mut self, name: &str, old: &str, new: &str) {
        if old == new {
            return;
        }
        let Some(file) = self.first_name(name) else {
            return;
        };
        let change = Change::between(old, new);
        let lines = self.files.entry(file);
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
    fn renamed_files_and_folders_are_followed_with_their_lines() {
        let mut moves = Moves::default();
        moves.renamed("src/a.rv", "src/b.rv");
        moves.renamed("src", "code");
        moves.edited("code/b.rv", "one\ntwo", "new\none\ntwo");
        assert_eq!(moves.name("src/a.rv"), "code/b.rv");
        assert_eq!(moves.name("srcs.rv"), "srcs.rv");
        assert_eq!(moves.now("src/a.rv", 2), Some(3));
        // A new file under an old name is not the one the game knows.
        moves.edited("src/a.rv", "x", "y\nx");
        assert_eq!(moves.now("src/a.rv", 2), Some(3));
    }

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
