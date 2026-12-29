//! The name that a misspelt one was likely meant to be.

use std::cell::Cell;

use rivet_syntax::Span;
use rivet_syntax::ast::Name;

use crate::completions;
use crate::context::{Checked, Context, Reported, Symbol};

/// How much is compared for one program at most, in letters times letters. Far more than
/// anyone's mistakes need; a program made of thousands of them only gets no more help.
const EFFORT: usize = 20_000_000;

/// Nobody mistypes a longer name, so none is compared.
const LONGEST: usize = 64;

/// What a name should have been.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// Anything that stands in an expression.
    Value,
    /// Something to call.
    Function,
    Enum,
    Struct,
    Event,
}

impl Wanted {
    fn takes(self, symbol: Symbol) -> bool {
        match self {
            Wanted::Value => true,
            Wanted::Function => matches!(symbol, Symbol::Function(_) | Symbol::Event(_)),
            Wanted::Enum => matches!(symbol, Symbol::Enum(_)),
            Wanted::Struct => matches!(symbol, Symbol::Struct(_)),
            Wanted::Event => matches!(symbol, Symbol::Event(_)),
        }
    }
}

/// What is left of [`EFFORT`].
pub struct Guesses(Cell<usize>);

impl Default for Guesses {
    fn default() -> Guesses {
        Guesses(Cell::new(EFFORT))
    }
}

impl Guesses {
    /// The one of `names` that `written` is likely meant to be: with at most a third of its
    /// letters wrong. There is none for a name that is among them.
    fn nearest<'n>(
        &self,
        written: &str,
        names: impl IntoIterator<Item = &'n str>,
    ) -> Option<&'n str> {
        let letters = written.chars().count();
        if self.0.get() == 0 || written.len() > LONGEST {
            return None;
        }
        let allowed = (letters / 3).max(1);
        let mut best = None;
        for name in names {
            if name == written {
                return None;
            }
            // Of names that differ more in length, too many letters are missing.
            let is_near =
                name.len() <= LONGEST && name.chars().count().abs_diff(letters) <= allowed;
            let effort = if is_near { 1 + letters * name.len() } else { 1 };
            self.0.set(self.0.get().saturating_sub(effort));
            if self.0.get() == 0 {
                return None;
            }
            if is_near {
                let found = (edits(written, name), !alike(written, name), name);
                best = Some(best.map_or(found, |best| found.min(best)));
            }
        }
        let (wrong, _, name) = best?;
        // One letter is not like any other letter.
        (wrong <= allowed && wrong < letters).then_some(name)
    }
}

impl<'a> Context<'a> {
    /// The question whether the closest of `names` was meant, if one is close to `written`.
    pub fn meant<'n>(
        &self,
        written: &str,
        names: impl IntoIterator<Item = &'n str>,
    ) -> Option<String> {
        let name = self.guesses.nearest(written, names)?;
        Some(format!("did you mean `{name}`?"))
    }

    /// Reports a mistake, with a help that there may be.
    pub fn error_maybe_help<T>(
        &mut self,
        span: Span,
        message: String,
        help: Option<String>,
    ) -> Checked<T> {
        match help {
            Some(help) => self.error_help(span, message, help),
            None => self.error(span, message),
        }
    }

    /// Reports a name that is not declared: with `message` and the closest name of what is
    /// `wanted`, or that only the other kind of project has it.
    pub fn unknown<T>(
        &mut self,
        name: &str,
        span: Span,
        wanted: Wanted,
        message: String,
    ) -> Checked<T> {
        self.unknown_beside(name, span, wanted, message, [])
    }

    /// The same where `locals` have names too.
    pub fn unknown_beside<'n, T>(
        &mut self,
        name: &str,
        span: Span,
        wanted: Wanted,
        message: String,
        locals: impl IntoIterator<Item = &'n str>,
    ) -> Checked<T>
    where
        'a: 'n,
    {
        if self.is_missing(name, span) {
            return Err(Reported);
        }
        if let Some(message) = crate::space::missing(self.target.kind(), "", name) {
            return self.error(span, message);
        }
        let own = self.symbols.iter().filter(|(own, (symbol, file))| {
            // The game cannot name what its tests declare.
            let is_seen = self.is_test(span) || !self.is_test_file(*file);
            wanted.takes(*symbol) && is_seen && !own.starts_with("__")
        });
        let own = own.map(|(own, _)| *own);
        let kind = self.target.kind();
        let words = completions::words(kind, "").filter(|word| match wanted {
            Wanted::Value => true,
            Wanted::Function => word.is_called(),
            _ => false,
        });
        let words = words.map(|word| word.word);
        let help = self.meant(name, locals.into_iter().chain(own).chain(words));
        self.error_maybe_help(span, message, help)
    }

    /// Reports a member of a stage that is not `wanted`.
    pub fn not_for_stage(&mut self, member: &Name, wanted: &str) -> Checked<()> {
        if self.is_missing(&member.text, member.span) {
            return Err(Reported);
        }
        self.error(
            member.span,
            format!("there is no {wanted} `{}`", member.text),
        )
    }

    /// Reports `object.name` of a built-in object that has no such field, or no such
    /// method if it is `called`.
    pub fn not_of<T>(
        &mut self,
        object: &str,
        called: bool,
        name: &Name,
        message: String,
    ) -> Checked<T> {
        let words = completions::words(self.target.kind(), object);
        let words = words.filter(|word| word.is_called() == called);
        let help = self.meant(&name.text, words.map(|word| word.word));
        self.error_maybe_help(name.span, message, help)
    }
}

/// Whether both begin with a capital or neither does: a type is rarely meant where a
/// variable was written.
fn alike(a: &str, b: &str) -> bool {
    let capital = |name: &str| name.starts_with(|c: char| c.is_uppercase());
    capital(a) == capital(b)
}

/// How many letters have to be added, removed, changed or swapped with the next one to
/// make `b` of `a`.
fn edits(a: &str, b: &str) -> usize {
    let [a, b]: [Vec<char>; 2] = [a, b].map(|name| name.to_lowercase().chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    let mut above = row.clone();
    for i in 1..=a.len() {
        let mut next = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let change = row[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            next[j] = change.min(row[j] + 1).min(next[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                next[j] = next[j].min(above[j - 2] + 1);
            }
        }
        above = std::mem::replace(&mut row, next);
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_close_name_is_meant() {
        let near = |written, names: &[&'static str]| {
            Guesses::default().nearest(written, names.iter().copied())
        };
        assert_eq!(near("hpp", &["n", "hp", "help"]), Some("hp"));
        assert_eq!(near("GOLD", &["old", "gold"]), Some("gold"));
        assert_eq!(near("hera", &["Hero", "hero"]), Some("hero"));
        assert_eq!(near("strat", &["stat", "start"]), Some("start"));
        assert_eq!(near("golden", &["silver", "iron"]), None);
        assert_eq!(near("a", &["b"]), None);
        assert_eq!(near("gold", &["gold", "golds"]), None, "it is there");
    }

    #[test]
    fn effort_ends() {
        let guesses = Guesses(Cell::new(100));
        assert_eq!(guesses.nearest("golf", ["gold"]), Some("gold"));
        assert_eq!(guesses.nearest("golf", ["gold"; 9]), None);
        assert_eq!(guesses.nearest("golf", ["gold"]), None);
    }
}
