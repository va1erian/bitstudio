//! Finds what a program declares and nothing uses.
//!
//! While a program is lowered, every name that is looked up is noted together with the
//! function, constant or variable whose code names it. All code is lowered, also that for
//! other machines, so the notes are the same whatever the target is. What cannot be reached
//! from a system, a handler, a test, a sound file or a component is not used, even if
//! something else names it that is not used either.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use rivet_syntax::ast::{File, Item, Name};
use rivet_syntax::{Diagnostic, Span};

use crate::context::Context;

/// Which names were looked up, and by what.
#[derive(Default)]
pub struct Uses<'a> {
    /// The declaration that is being lowered. Nothing names systems, handlers and tests,
    /// so what they use is used.
    user: Option<&'a str>,
    /// The source that this is in.
    file: Option<u16>,
    /// By user, what it names.
    named: RefCell<HashMap<Option<&'a str>, HashSet<&'a str>>>,
    /// What each source names.
    by_file: RefCell<HashSet<(u16, &'a str)>>,
    /// The `let`s in functions, by the position of their names, and whether they are used.
    variables: RefCell<BTreeMap<Span, bool>>,
}

impl<'a> Uses<'a> {
    /// Something declared outside functions was looked up.
    pub fn name(&self, name: &'a str) {
        let mut named = self.named.borrow_mut();
        named.entry(self.user).or_default().insert(name);
        if let Some(file) = self.file {
            self.by_file.borrow_mut().insert((file, name));
        }
    }

    /// The source whose code is being lowered, if it is known.
    pub fn file(&self) -> Option<u16> {
        self.file
    }

    /// What the sources name that are `wanted`.
    pub fn named_by(&self, wanted: impl Fn(u16) -> bool) -> HashSet<&'a str> {
        let all = self.by_file.borrow();
        let named = all.iter().filter(|(by, _)| wanted(*by));
        named.map(|(_, name)| *name).collect()
    }

    /// A function declares a variable.
    pub fn declare(&self, at: Span) {
        self.variables.borrow_mut().entry(at).or_default();
    }

    /// The variable with its name there was looked up.
    pub fn variable(&self, at: Span) {
        self.variables.borrow_mut().insert(at, true);
    }

    /// Everything that is used.
    fn reached(&self) -> HashSet<&'a str> {
        let named = self.named.borrow();
        let mut reached = HashSet::new();
        let mut users = vec![None];
        while let Some(user) = users.pop() {
            for name in named.get(&user).into_iter().flatten() {
                if reached.insert(*name) {
                    users.push(Some(*name));
                }
            }
        }
        reached
    }
}

impl<'a> Context<'a> {
    /// Runs `body`, which lowers the declaration of `user`.
    pub fn using<T>(&mut self, user: &'a Name, body: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.uses.user.replace(&user.text);
        let result = self.within(user.span.file, body);
        self.uses.user = outer;
        result
    }

    /// Runs `body`, which lowers what is in the source `file`.
    pub fn within<T>(&mut self, file: u16, body: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.uses.file.replace(file);
        let result = body(self);
        self.uses.file = outer;
        result
    }
}

/// A warning for each function, constant and variable that nothing uses. `trees` are the
/// program's own, without the prelude, and are lowered already.
pub fn warnings(cx: &Context<'_>, trees: &[File], sources: &[crate::Source]) -> Vec<Diagnostic> {
    let reached = cx.uses.reached();
    let items = trees.iter().flat_map(|file| &file.items);
    let items = items.filter_map(declared);
    let items = items.filter(|(name, _)| !reached.contains(name.text.as_str()));
    let items = items.map(|(name, what)| (name.span, name.text.as_str(), what));
    let variables = cx.uses.variables.borrow();
    let variables = variables.iter().filter(|(_, used)| !**used);
    let variables = variables.filter_map(|(at, _)| {
        // The prelude is not among the sources.
        let text = &sources.get(usize::from(at.file))?.text;
        let name = text.get(at.start as usize..at.end as usize)?;
        Some((*at, name, "variable"))
    });
    items
        .chain(variables)
        .filter(|(_, name, _)| !name.starts_with('_'))
        .map(|(at, name, what)| {
            let help = format!("remove it, or call it `_{name}` to keep it");
            Diagnostic::new(at, format!("nothing uses the {what} `{name}`")).help(help)
        })
        .collect()
}

/// The name of an item that is of no use unless something names it, and what it is.
fn declared(item: &Item) -> Option<(&Name, &'static str)> {
    match item {
        Item::Function(function) if function.body.is_some() => Some((&function.name, "function")),
        Item::Let(variable) if variable.mutable => Some((&variable.name, "variable")),
        Item::Let(variable) => Some((&variable.name, "constant")),
        _ => None,
    }
}
