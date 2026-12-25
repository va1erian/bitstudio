//! The trees of the Variables, Watches and Entities tabs.
//!
//! A tree is a flat list in display order. Each node has a key that means the
//! same in the next snapshot, which is how what the user opened and selected
//! outlives a refresh.

use crate::game::debug::Snapshot;
use rivet_pc::debug::{Entity, Variable, Watch};
use std::collections::BTreeSet;

/// The most characters a value inside a watch's summary takes.
const SUMMARY: usize = 60;

/// One row of a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// What the row is about, the same from one snapshot to the next.
    pub key: String,
    /// What the row says.
    pub label: String,
    /// How far it is inside other rows.
    pub depth: u16,
    /// Whether it has rows inside.
    pub expandable: bool,
    /// Whether those are shown.
    pub open: bool,
    /// Whether its box is ticked, in a tree with boxes.
    pub checked: bool,
}

impl Node {
    /// Whether every row around this one is open: `above` holds the open state
    /// of the rows around the previous one, outermost first.
    pub fn visible(&self, above: &mut Vec<bool>) -> bool {
        above.truncate(self.depth.into());
        let visible = above.iter().all(|&open| open);
        above.push(self.open);
        visible
    }
}

/// The rows the user opened or closed, against how they start.
#[derive(Clone, Debug, Default)]
pub struct Opened(BTreeSet<String>);

impl Opened {
    /// Whether the row of `key` is open, when it starts as `default`.
    fn is(&self, key: &str, default: bool) -> bool {
        default != self.0.contains(key)
    }

    /// Notes that the user opened or closed `node`.
    pub fn set(&mut self, node: &Node, open: bool) {
        if node.open != open && !self.0.remove(&node.key) {
            self.0.insert(node.key.clone());
        }
    }
}

struct Builder<'a> {
    opened: &'a Opened,
    nodes: Vec<Node>,
}

impl Builder<'_> {
    fn push(&mut self, key: String, label: String, depth: u16, inside: Option<bool>) {
        self.nodes.push(Node {
            open: inside.is_some_and(|default| self.opened.is(&key, default)),
            expandable: inside.is_some(),
            key,
            label,
            depth,
            checked: false,
        });
    }

    /// `variable` and what is inside it, under the section `section`.
    fn variable(&mut self, section: &str, variable: &Variable, depth: u16) {
        let key = format!("{section}/{}", variable.path);
        let label = match variable.elements {
            Some(count) => format!("{}  ({count} elements)", variable.name),
            None if variable.value.is_empty() => variable.name.clone(),
            None => format!("{} = {}", variable.name, variable.value),
        };
        let inside = (!variable.children.is_empty()).then_some(false);
        self.push(key.clone(), label, depth, inside);
        for child in &variable.children {
            self.variable(section, child, depth + 1);
        }
        let listed = variable.children.len();
        let left = variable.elements.map_or(0, |count| count as usize)
            - listed.min(variable.elements.map_or(0, |count| count as usize));
        if left > 0 {
            let path = &variable.path;
            let label = format!("{left} more: watch {path}[{listed}] and on");
            self.push(format!("{key}/more"), label, depth + 1, None);
        }
    }

    fn section(&mut self, key: &str, title: &str, variables: &[Variable]) {
        if variables.is_empty() {
            self.push(key.to_owned(), format!("{title}: none"), 0, None);
            return;
        }
        self.push(key.to_owned(), title.to_owned(), 0, Some(true));
        for variable in variables {
            self.variable(key, variable, 1);
        }
    }
}

/// The locals of the selected call and the globals.
pub fn variables(snapshot: &Snapshot, opened: &Opened) -> Vec<Node> {
    let mut builder = Builder {
        opened,
        nodes: Vec::new(),
    };
    if !snapshot.stack.is_empty() {
        builder.section("locals", "Locals", &snapshot.locals);
    }
    builder.section("globals", "Globals", &snapshot.globals);
    builder.nodes
}

/// A value and what is inside it, in one line.
fn summary(variable: &Variable) -> String {
    let inside = &variable.children;
    let braces =
        variable.elements.is_none() && !inside.is_empty() && !variable.value.starts_with('#');
    let listed = |named: bool| {
        let mut text = String::new();
        for child in inside {
            if !text.is_empty() {
                text.push_str(", ");
            }
            if named {
                text.push_str(&format!("{} = ", child.name));
            }
            text.push_str(&summary(child));
            if text.chars().count() > SUMMARY {
                break;
            }
        }
        if text.chars().count() > SUMMARY {
            text = text.chars().take(SUMMARY).collect();
            text.push('…');
        }
        text
    };
    if variable.elements.is_some() {
        format!("[{}]", listed(false))
    } else if braces || variable.value.is_empty() {
        format!("{{{}}}", listed(true))
    } else {
        variable.value.clone()
    }
}

/// Each watch with its value, or why it has none. `values` is empty until a
/// snapshot knows the watches.
pub fn watch_list(watches: &[Watch], values: &[Result<Variable, String>]) -> Vec<Node> {
    let rows = watches.iter().enumerate().map(|(index, watch)| {
        let path = watch.path.to_string();
        let label = match values.get(index) {
            Some(Ok(value)) => format!("{path} = {}", summary(value)),
            Some(Err(problem)) => format!("{path}: {problem}"),
            None => path.clone(),
        };
        Node {
            key: path,
            label,
            depth: 0,
            expandable: false,
            open: false,
            checked: watch.stop,
        }
    });
    rows.collect()
}

fn names(entity: &Entity) -> String {
    let names: Vec<&str> = entity.components.iter().map(|c| c.name.as_str()).collect();
    names.join(", ")
}

/// The entities by slot, only those with the component `with` if one is given.
pub fn entities(snapshot: &Snapshot, with: Option<&str>, opened: &Opened) -> Vec<Node> {
    let mut builder = Builder {
        opened,
        nodes: Vec::new(),
    };
    let shown = snapshot
        .entities
        .iter()
        .filter(|entity| with.is_none_or(|with| entity.components.iter().any(|c| c.name == with)));
    for entity in shown {
        let key = format!("#{}", entity.slot);
        let label = format!("{key}   {}", names(entity));
        let inside = (!entity.components.is_empty()).then_some(false);
        builder.push(key.clone(), label, 0, inside);
        for component in &entity.components {
            let part = format!("{key}/{}", component.name);
            let inside = (!component.fields.is_empty()).then_some(true);
            builder.push(part.clone(), component.name.clone(), 1, inside);
            for (field, value) in &component.fields {
                let label = format!("{field} = {value}");
                builder.push(format!("{part}.{field}"), label, 2, None);
            }
        }
    }
    if builder.nodes.is_empty() {
        let label = match with {
            Some(with) => format!("No entity has {with}"),
            None => "No entities".to_owned(),
        };
        builder.push("none".to_owned(), label, 0, None);
    }
    builder.nodes
}

#[cfg(test)]
mod tests;
