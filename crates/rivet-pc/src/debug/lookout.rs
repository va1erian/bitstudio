//! Values that are told whenever they change, frame by frame.

use rivet_mir::debug::Kind;

use super::path::Path;
use super::value::{MAX_ELEMENTS, Variable, text};
use super::view::{Place, View};

/// The most changes that one line tells of the elements that are not listed.
const MAX_CHANGES: usize = 8;

/// Looks at some values between frames.
pub(super) struct Lookout {
    paths: Vec<Path>,
    /// What each was.
    last: Vec<Option<Seen>>,
}

/// What a value was.
#[derive(PartialEq, Eq)]
struct Seen {
    /// Its text, in which long arrays are cut short.
    text: String,
    /// What the text leaves out.
    rest: Vec<Rest>,
}

/// The elements of a long array that are not listed.
#[derive(PartialEq, Eq)]
struct Rest {
    path: Path,
    kind: Kind,
    values: Vec<i32>,
}

impl Lookout {
    pub fn new(paths: &[Path]) -> Lookout {
        Lookout {
            paths: paths.to_vec(),
            last: paths.iter().map(|_| None).collect(),
        }
    }

    /// Those that are not what they were, as `path = value`. At first that is all.
    pub fn look(&mut self, view: View<'_>) -> Vec<String> {
        let mut changed = Vec::new();
        for (path, last) in self.paths.iter().zip(&mut self.last) {
            let now = seen(view, path);
            if last.as_ref().is_none_or(|last| last.text != now.text) {
                changed.push(format!("{path} = {}", now.text));
            }
            let before = last.iter().flat_map(|last| &last.rest);
            for (old, new) in before.zip(&now.rest) {
                changed.extend(differences(view, old, new));
            }
            *last = Some(now);
        }
        changed
    }
}

/// Fails if a path begins with something that the program does not have, and so can never
/// have a value.
pub(super) fn known(view: View<'_>, path: &Path) -> Result<(), String> {
    let mut missing = None;
    path.roots(&mut |root| {
        let is_component = view.table.info.components.iter().any(|c| c.name == root);
        if view.global(root).is_none() && !is_component {
            missing.get_or_insert_with(|| root.to_owned());
        }
    });
    match missing {
        Some(name) => Err(format!(
            "there is no global `{name}`, or nothing uses it, so there is no `{path}` to watch"
        )),
        None => Ok(()),
    }
}

/// The value at `path` on one line, or why there is none now.
fn seen(view: View<'_>, path: &Path) -> Seen {
    let mut rest = Vec::new();
    let text = match view.resolve(None, path) {
        Ok(place) => {
            unlisted(view, path, &place, &mut rest);
            line(&view.variable(String::new(), path.clone(), &place, false))
        }
        Err(message) => format!("({message})"),
    };
    Seen { text, rest }
}

/// Finds what is not listed of the arrays in `place`. Only variables have long ones.
fn unlisted(view: View<'_>, path: &Path, place: &Place, found: &mut Vec<Rest>) {
    match place {
        Place::Array { base, len, kind } if *len > MAX_ELEMENTS => found.push(Rest {
            path: path.clone(),
            kind: *kind,
            values: (MAX_ELEMENTS..*len).map(|i| view.read(base + i)).collect(),
        }),
        Place::Group { prefix } => {
            for name in view.members(prefix) {
                if let Ok(place) = view.member(prefix, name, None) {
                    unlisted(view, &path.clone().field(name), &place, found);
                }
            }
        }
        _ => {}
    }
}

/// The elements that are not listed and have changed, on one line.
fn differences(view: View<'_>, old: &Rest, new: &Rest) -> Option<String> {
    let pairs = old.values.iter().zip(&new.values);
    let changed = (MAX_ELEMENTS..).zip(pairs).filter(|(_, (a, b))| a != b);
    let changed: Vec<(u32, i32)> = changed.map(|(index, (_, now))| (index, *now)).collect();
    if changed.is_empty() {
        return None;
    }
    let shown = changed.iter().take(MAX_CHANGES).map(|(index, now)| {
        let value = text(view.table, new.kind, *now);
        format!("{}[{index}] = {value}", new.path)
    });
    let mut line = shown.collect::<Vec<_>>().join(", ");
    if changed.len() > MAX_CHANGES {
        line += &format!(", and {} more", changed.len() - MAX_CHANGES);
    }
    Some(line)
}

fn line(variable: &Variable) -> String {
    if variable.children.is_empty() {
        return variable.value.clone();
    }
    let parts = variable.children.iter();
    if let Some(all) = variable.elements {
        let mut parts: Vec<String> = parts.map(line).collect();
        let more = (all as usize).saturating_sub(parts.len());
        if more > 0 {
            parts.push(format!("and {more} more"));
        }
        return format!("[{}]", parts.join(", "));
    }
    let parts: Vec<String> = parts
        .map(|part| format!("{}: {}", part.name, line(part)))
        .collect();
    format!("{{ {} }}", parts.join(", "))
}
