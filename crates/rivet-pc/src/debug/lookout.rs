//! Values that are told whenever they change, frame by frame.

use super::path::Path;
use super::value::Variable;
use super::view::View;

/// Looks at some values between frames.
pub(super) struct Lookout {
    paths: Vec<Path>,
    /// What each was, as text.
    last: Vec<Option<String>>,
}

impl Lookout {
    pub fn new(paths: &[Path]) -> Lookout {
        Lookout {
            paths: paths.to_vec(),
            last: vec![None; paths.len()],
        }
    }

    /// Those that are not what they were, as `path = value`. At first that is all.
    pub fn look(&mut self, view: View<'_>) -> Vec<String> {
        let mut changed = Vec::new();
        for (path, last) in self.paths.iter().zip(&mut self.last) {
            let now = shown(view, path);
            if last.as_ref() != Some(&now) {
                changed.push(format!("{path} = {now}"));
                *last = Some(now);
            }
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
fn shown(view: View<'_>, path: &Path) -> String {
    match view.resolve(None, path) {
        Ok(place) => line(&view.variable(String::new(), path.clone(), &place, false)),
        Err(message) => format!("({message})"),
    }
}

fn line(variable: &Variable) -> String {
    if variable.children.is_empty() {
        return variable.value.clone();
    }
    let parts = variable.children.iter();
    if variable.elements.is_some() {
        let parts: Vec<String> = parts.map(line).collect();
        return format!("[{}]", parts.join(", "));
    }
    let parts: Vec<String> = parts
        .map(|part| format!("{}: {}", part.name, line(part)))
        .collect();
    format!("{{ {} }}", parts.join(", "))
}
