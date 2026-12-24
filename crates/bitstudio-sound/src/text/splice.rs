//! The smallest replacement that turns a text into another.

/// A replacement in a text. Positions count characters, as editors do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Splice {
    /// The first character replaced.
    pub start: usize,
    /// The one after the last.
    pub end: usize,
    /// What takes their place.
    pub text: String,
}

impl Splice {
    /// What turns `old` into `new`, or `None` if they are the same.
    pub fn between(old: &str, new: &str) -> Option<Splice> {
        if old == new {
            return None;
        }
        let same = |(a, b): &(char, char)| a == b;
        let before = old.chars().zip(new.chars()).take_while(same).count();
        let (old, new): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
        let (old_rest, new_rest) = (&old[before..], &new[before..]);
        let ends = old_rest.iter().rev().zip(new_rest.iter().rev());
        let after = ends.take_while(|(a, b)| a == b).count();
        Some(Splice {
            start: before,
            end: old.len() - after,
            text: new_rest[..new_rest.len() - after].iter().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_differs_is_replaced() {
        let splice = |old, new| Splice::between(old, new).map(|s| (s.start, s.end, s.text));
        assert_eq!(splice("same", "same"), None);
        assert_eq!(splice("é 12 b", "é 15 b"), Some((3, 4, "5".to_owned())));
        // What both have in common is not counted twice.
        assert_eq!(splice("a a", "a a a"), Some((3, 3, " a".to_owned())));
        assert_eq!(splice("aba", "a"), Some((1, 3, String::new())));
    }
}
