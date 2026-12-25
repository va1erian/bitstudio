//! Where the program is to stop: breakpoints by file and line, which follow the
//! text as it is edited. They are kept in memory only.

use std::collections::BTreeMap;
use std::fmt;

/// Whether `file` is one that code runs from, so that it can have breakpoints.
pub fn takes_breakpoints(file: &str) -> bool {
    file.ends_with(".rv")
}

/// One breakpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breakpoint<'a> {
    /// The path from the project's folder, with `/`.
    pub file: &'a str,
    /// The line, counting from 1.
    pub line: usize,
    /// When to stop there; none means always.
    pub condition: Option<&'a str>,
    /// Which breakpoint this is. It stays the same while its line moves, and
    /// none made later gets it.
    pub id: u64,
}

impl<'a> Breakpoint<'a> {
    fn of(((file, line), entry): (&'a (String, usize), &'a Entry)) -> Breakpoint<'a> {
        Breakpoint {
            file,
            line: *line,
            condition: entry.condition.as_deref(),
            id: entry.id,
        }
    }
}

impl fmt::Display for Breakpoint<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)?;
        match self.condition {
            Some(condition) => write!(f, " if {condition}"),
            None => Ok(()),
        }
    }
}

/// What `name` is called after the file or folder `from` is renamed to `to`;
/// none if that does not rename it.
pub(super) fn renamed_name(name: &str, from: &str, to: &str) -> Option<String> {
    let rest = name.strip_prefix(from)?;
    (rest.is_empty() || rest.starts_with('/')).then(|| format!("{to}{rest}"))
}

/// The breakpoints of a project. A line has at most one.
#[derive(Clone, Debug, Default)]
pub struct Breakpoints {
    all: BTreeMap<(String, usize), Entry>,
    /// How many were ever made.
    made: u64,
}

#[derive(Clone, Debug)]
struct Entry {
    id: u64,
    condition: Option<String>,
}

impl Breakpoints {
    /// The breakpoint on `line` of `file`, if there is one.
    pub fn get(&self, file: &str, line: usize) -> Option<Breakpoint<'_>> {
        let entry = self.all.get_key_value(&(file.to_owned(), line))?;
        Some(Breakpoint::of(entry))
    }

    /// Every breakpoint, ordered by file and then line.
    pub fn iter(&self) -> impl Iterator<Item = Breakpoint<'_>> {
        self.all.iter().map(Breakpoint::of)
    }

    /// The lines of `file` that have one, counting from 1.
    pub fn lines<'a>(&'a self, file: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.iter().filter(move |b| b.file == file).map(|b| b.line)
    }

    /// Makes a breakpoint without a condition, or removes the one there. True
    /// if there is one now.
    pub fn toggle(&mut self, file: &str, line: usize) -> bool {
        let key = (file.to_owned(), line);
        if self.all.remove(&key).is_some() {
            return false;
        }
        self.insert(key, None);
        true
    }

    fn insert(&mut self, key: (String, usize), condition: Option<String>) {
        self.made += 1;
        let id = self.made;
        self.all.insert(key, Entry { id, condition });
    }

    /// Gives the breakpoint on `line` a condition, making it if there is none.
    /// A blank condition takes the condition away.
    pub fn set_condition(&mut self, file: &str, line: usize, condition: &str) {
        let condition = condition.trim();
        let condition = (!condition.is_empty()).then(|| condition.to_owned());
        match self.all.get_mut(&(file.to_owned(), line)) {
            Some(entry) => entry.condition = condition,
            None => self.insert((file.to_owned(), line), condition),
        }
    }

    /// Removes every breakpoint.
    pub fn clear(&mut self) {
        self.all.clear();
    }

    /// Takes the breakpoints of `file` out, with their lines.
    fn take(&mut self, file: &str) -> Vec<(usize, Entry)> {
        let lines: Vec<usize> = self.lines(file).collect();
        lines
            .into_iter()
            .filter_map(|line| Some((line, self.all.remove(&(file.to_owned(), line))?)))
            .collect()
    }

    /// Moves the breakpoints of `file` along with a change of its text from
    /// `old` to `new`. Those on lines that are gone are dropped.
    pub fn edited(&mut self, file: &str, old: &str, new: &str) {
        if old == new || self.lines(file).next().is_none() {
            return;
        }
        let change = Change::between(old, new);
        for (line, entry) in self.take(file) {
            if let Some(line) = change.follow(line - 1) {
                // A line joined to one that has its own keeps that one.
                let key = (file.to_owned(), line + 1);
                self.all.entry(key).or_insert(entry);
            }
        }
    }

    /// The files at or under `name` that have breakpoints.
    fn under(&self, name: &str) -> Vec<String> {
        let folder = format!("{name}/");
        let mut files: Vec<String> = self
            .iter()
            .filter(|b| b.file == name || b.file.starts_with(&folder))
            .map(|b| b.file.to_owned())
            .collect();
        files.dedup();
        files
    }

    /// Carries the breakpoints of a renamed file or folder along. A file that
    /// no longer holds code loses them.
    pub fn renamed(&mut self, from: &str, to: &str) {
        for file in self.under(from) {
            let Some(new) = renamed_name(&file, from, to) else {
                continue;
            };
            let taken = self.take(&file);
            if takes_breakpoints(&new) {
                for (line, entry) in taken {
                    self.all.insert((new.clone(), line), entry);
                }
            }
        }
    }

    /// Drops the breakpoints of a deleted file or folder.
    pub fn removed(&mut self, name: &str) {
        for file in self.under(name) {
            self.take(&file);
        }
    }
}

/// The lines two texts differ in: what is left between the lines they start
/// with and end with alike.
pub(super) struct Change<'a> {
    old: Vec<&'a str>,
    new: Vec<&'a str>,
    /// How many lines at the start are alike.
    head: usize,
    /// How many lines at the end are alike, not counted in `head`.
    tail: usize,
}

impl<'a> Change<'a> {
    pub(super) fn between(old: &'a str, new: &'a str) -> Change<'a> {
        let old: Vec<&str> = old.split('\n').collect();
        let new: Vec<&str> = new.split('\n').collect();
        let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let most = old.len().min(new.len()) - head;
        let pairs = old.iter().rev().zip(new.iter().rev());
        let tail = pairs.take(most).take_while(|(a, b)| a == b).count();
        Change {
            old,
            new,
            head,
            tail,
        }
    }

    /// Where line `line` of the old text is in the new one, counting from 0.
    pub(super) fn follow(&self, line: usize) -> Option<usize> {
        if line < self.head {
            return Some(line);
        }
        let old_end = self.old.len() - self.tail;
        let new_end = self.new.len() - self.tail;
        if line >= old_end {
            return Some(line - old_end + new_end);
        }
        if line < new_end {
            // Changed in place.
            return Some(line);
        }
        self.joined(line, new_end)
    }

    /// Where a line went that was joined to the end of the one before it.
    fn joined(&self, line: usize, new_end: usize) -> Option<usize> {
        let text = self.old.get(line)?.trim_start();
        let last = new_end.checked_sub(1).filter(|&last| last >= self.head)?;
        (!text.is_empty() && self.new[last].ends_with(text)).then_some(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(breakpoints: &Breakpoints) -> Vec<String> {
        breakpoints.iter().map(|b| b.to_string()).collect()
    }

    /// The lines left after `old` became `new`, with breakpoints on `lines`.
    fn moved(lines: &[usize], old: &str, new: &str) -> Vec<usize> {
        let mut breakpoints = Breakpoints::default();
        for &line in lines {
            breakpoints.toggle("a.rv", line);
        }
        breakpoints.edited("a.rv", old, new);
        breakpoints.lines("a.rv").collect()
    }

    const TEXT: &str = "one\ntwo\n    three\nfour\n";

    #[test]
    fn they_are_listed_in_order_with_their_conditions() {
        let mut breakpoints = Breakpoints::default();
        assert!(breakpoints.toggle("src/b.rv", 2));
        assert!(breakpoints.toggle("src/a.rv", 10));
        breakpoints.set_condition("src/a.rv", 9, "  lives == 0 ");
        assert_eq!(
            listed(&breakpoints),
            ["src/a.rv:9 if lives == 0", "src/a.rv:10", "src/b.rv:2"]
        );
        breakpoints.set_condition("src/a.rv", 9, " ");
        assert_eq!(breakpoints.get("src/a.rv", 9).unwrap().condition, None);
        assert!(!breakpoints.toggle("src/a.rv", 9));
        assert_eq!(breakpoints.get("src/a.rv", 9), None);
        breakpoints.clear();
        assert!(listed(&breakpoints).is_empty());
    }

    #[test]
    fn lines_added_and_removed_above_move_them() {
        let above = "one\nextra\nmore\ntwo\n    three\nfour\n";
        assert_eq!(moved(&[1, 3], TEXT, above), [1, 5]);
        assert_eq!(moved(&[1, 5], above, TEXT), [1, 3]);
    }

    #[test]
    fn enter_at_the_start_moves_the_line_and_at_its_end_leaves_it() {
        let before = "one\ntwo\n\n    three\nfour\n";
        assert_eq!(moved(&[3], TEXT, before), [4]);
        let after = "one\ntwo\n    three\n    \nfour\n";
        assert_eq!(moved(&[3], TEXT, after), [3]);
        let split = "one\ntwo\n    th\n    ree\nfour\n";
        assert_eq!(moved(&[3], TEXT, split), [3]);
    }

    #[test]
    fn a_line_changed_in_place_keeps_its_breakpoint() {
        let renamed = "uno\ndos\n    three\nfour\n";
        assert_eq!(moved(&[1, 2, 3], TEXT, renamed), [1, 2, 3]);
    }

    #[test]
    fn deleted_lines_lose_theirs() {
        assert_eq!(moved(&[2, 3, 4], TEXT, "one\nfour\n"), [2]);
        assert_eq!(
            moved(&[2], TEXT, "one\n    three\nfour\n"),
            [] as [usize; 0]
        );
        assert_eq!(moved(&[1, 4], TEXT, ""), [] as [usize; 0]);
    }

    #[test]
    fn a_joined_line_keeps_it_and_never_two_share_a_line() {
        let joined = "one\ntwothree\nfour\n";
        assert_eq!(moved(&[3], TEXT, joined), [2]);
        assert_eq!(moved(&[2, 3], TEXT, joined), [2]);
        let mut breakpoints = Breakpoints::default();
        breakpoints.set_condition("a.rv", 2, "first");
        breakpoints.set_condition("a.rv", 3, "second");
        breakpoints.edited("a.rv", TEXT, joined);
        assert_eq!(listed(&breakpoints), ["a.rv:2 if first"]);
    }

    #[test]
    fn renaming_and_deleting_carry_files_and_folders() {
        let mut breakpoints = Breakpoints::default();
        breakpoints.toggle("src/a.rv", 1);
        breakpoints.set_condition("src/b.rv", 2, "x");
        breakpoints.toggle("srcs.rv", 3);
        breakpoints.renamed("src", "code");
        assert_eq!(
            listed(&breakpoints),
            ["code/a.rv:1", "code/b.rv:2 if x", "srcs.rv:3"]
        );
        breakpoints.renamed("code/a.rv", "code/a.txt");
        breakpoints.removed("code");
        assert_eq!(listed(&breakpoints), ["srcs.rv:3"]);
    }
}
