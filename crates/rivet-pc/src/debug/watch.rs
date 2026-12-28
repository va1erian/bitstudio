//! Watched values, and noticing that one changed.

use rivet_mir::debug::Kind;
use serde::{Deserialize, Serialize};

use super::image::Table;
use super::path::Path;
use super::value::text;
use super::view::{Place, Scope, View, head};

/// A value to keep an eye on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// The value.
    pub path: Path,
    /// Whether to stop when it has changed.
    pub stop: bool,
}

/// The values inside a watched place.
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    values: Vec<(i32, Kind)>,
    /// Whether the place is an array, whose values are its elements.
    array: bool,
}

/// What a watch said when it changed.
#[derive(Debug)]
pub(super) struct Change {
    pub watch: usize,
    pub from: String,
    pub to: String,
}

#[derive(Debug)]
struct State {
    index: usize,
    path: Path,
    /// The function whose locals the names mean, which is none for globals.
    /// Unknown until the path has had a value.
    home: Option<Option<usize>>,
    last: Option<Snapshot>,
}

/// The watches that can stop the program.
#[derive(Debug, Default)]
pub(super) struct Watches(Vec<State>);

impl Watches {
    pub fn set(&mut self, watches: &[Watch], view: View<'_>, scope: Scope) {
        let stopping = watches.iter().enumerate().filter(|(_, w)| w.stop);
        self.0 = stopping
            .map(|(index, watch)| State {
                index,
                path: watch.path.clone(),
                home: None,
                last: None,
            })
            .collect();
        self.restart(view, scope);
    }

    /// Forgets the values seen, and takes those of now.
    pub fn restart(&mut self, view: View<'_>, scope: Scope) {
        for state in &mut self.0 {
            state.home = None;
            state.last = None;
            state.look(view, scope);
        }
    }

    /// Looks at all watched values from `scope`, and tells the first that is
    /// not what it was.
    pub fn check(&mut self, view: View<'_>, scope: Scope) -> Option<Change> {
        let mut first = None;
        for state in &mut self.0 {
            let change = state.look(view, scope);
            first = first.or(change);
        }
        first
    }
}

impl State {
    fn look(&mut self, view: View<'_>, scope: Scope) -> Option<Change> {
        let seen = match self.home {
            Some(home) => scope.filter(|&(func, _)| home == Some(func)),
            None => scope,
        };
        let place = view.resolve(seen, &self.path).ok()?;
        if self.home.is_none() {
            self.home = Some(self.local_of(view, seen));
        }
        let mut now = Snapshot {
            values: Vec::new(),
            array: matches!(place, Place::Array { .. }),
        };
        gather(view, &place, &mut now.values);
        let change = self.last.as_ref().filter(|last| **last != now);
        let change = change.map(|last| self.describe(view.table, last, &now));
        self.last = Some(now);
        change
    }

    /// The function of `scope`, if the path names one of its locals.
    fn local_of(&self, view: View<'_>, scope: Scope) -> Option<usize> {
        let locals = view.locals(scope);
        let mut named = false;
        self.path
            .roots(&mut |root| named |= locals.iter().any(|l| head(&l.name) == root));
        scope.filter(|_| named).map(|(func, _)| func)
    }

    fn describe(&self, table: &Table, last: &Snapshot, now: &Snapshot) -> Change {
        let pairs = last.values.iter().zip(&now.values);
        let at = pairs.take_while(|(a, b)| a == b).count();
        let show = |snapshot: &Snapshot| {
            let value = snapshot.values.get(at);
            let value = value.map_or_else(|| "nothing".into(), |&(v, k)| text(table, k, v));
            match snapshot.array {
                true => format!("[{at}] = {value}"),
                false => value,
            }
        };
        Change {
            watch: self.index,
            from: show(last),
            to: show(now),
        }
    }
}

/// All the values of `place`. Entities held in variables count as their number.
fn gather(view: View<'_>, place: &Place, into: &mut Vec<(i32, Kind)>) {
    match place {
        Place::Scalar { slot, kind } => into.push((view.read(*slot), *kind)),
        Place::Unused => {}
        Place::Array { base, len, kind } => {
            into.extend((0..*len).map(|i| (view.read(base + i), *kind)));
        }
        Place::Group { prefix } => gather_members(view, prefix, None, into),
        Place::Element { prefix, index } => gather_members(view, prefix, Some(*index), into),
        Place::Component { entity, component } => {
            for field in &view.component_info(*component).fields {
                gather(view, &view.field(*entity, field), into);
            }
        }
        Place::Parts(parts) => {
            for (_, part) in parts {
                gather(view, part, into);
            }
        }
        Place::Entity(entity) => {
            into.push((view.bits((*entity).into()) as i32, Kind::Int));
            for component in 0..view.table.info.components.len() {
                if view.has(*entity, component) {
                    let entity = *entity;
                    gather(view, &Place::Component { entity, component }, into);
                }
            }
        }
    }
}

fn gather_members(view: View<'_>, prefix: &str, index: Option<u32>, into: &mut Vec<(i32, Kind)>) {
    for member in view.members(prefix) {
        if let Ok(place) = view.member(prefix, member, index) {
            gather(view, &place, into);
        }
    }
}
