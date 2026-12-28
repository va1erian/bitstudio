//! The entities and the systems.

use rivet_mir::debug::{QueryInfo, SystemInfo};
use serde::{Deserialize, Serialize};

use super::debugger::Debugger;
use super::value::text;
use super::view::{Place, View};

/// An entity that exists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    /// Its number.
    pub slot: u16,
    /// What it has.
    pub components: Vec<EntityComponent>,
}

/// A component of an entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityComponent {
    /// Its number in [`DebugInfo::components`](super::DebugInfo::components).
    pub component: usize,
    /// Its name.
    pub name: String,
    /// Each field's name and value.
    pub fields: Vec<(String, String)>,
}

/// A system, in the order they run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct System {
    /// Its name.
    pub name: String,
    /// The source file.
    pub file: String,
    /// The line with its name.
    pub line: u32,
    /// Whether it only runs while a condition holds.
    pub conditional: bool,
    /// The loops over entities written in it.
    pub queries: Vec<Query>,
    /// The instructions it ran in the last whole frame, what it calls
    /// included.
    pub instructions: u64,
    /// Whether it stops when it starts.
    pub breaks: bool,
}

/// A loop over entities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Query {
    /// What it asks for, such as `(mut Pos, Ball, !Dead)`.
    pub text: String,
    /// The line it starts on.
    pub line: u32,
    /// How many entities it would visit now.
    pub matches: u32,
}

impl Debugger {
    /// The entities that exist, by number.
    pub fn entities(&self) -> Vec<Entity> {
        let view = self.view();
        live(view)
            .map(|slot| Entity {
                slot,
                components: components(view, slot),
            })
            .collect()
    }

    /// The systems of the program.
    pub fn systems(&self) -> Vec<System> {
        let view = self.view();
        let systems = view.table.info.systems.iter().enumerate();
        systems
            .filter_map(|(index, info)| self.system(view, index, info))
            .collect()
    }

    fn system(&self, view: View<'_>, index: usize, info: &SystemInfo) -> Option<System> {
        let func = view.table.func(info.func.index())?;
        let file = view.table.files.get(usize::from(func.at.file));
        Some(System {
            name: func.name.clone(),
            file: file.cloned().unwrap_or_default(),
            line: func.at.line,
            conditional: info.conditional,
            queries: info.queries.iter().map(|q| query(view, q)).collect(),
            instructions: self.control.instructions_of(index),
            breaks: self.control.breaks_on(index),
        })
    }
}

fn live(view: View<'_>) -> impl Iterator<Item = u16> + '_ {
    let slots = 0..view.capacity() as u16;
    slots.filter(move |&slot| view.bits(slot.into()) & 1 != 0)
}

fn components(view: View<'_>, slot: u16) -> Vec<EntityComponent> {
    let all = view.table.info.components.iter().enumerate();
    all.filter(|&(component, _)| view.has(slot, component))
        .map(|(component, info)| {
            let fields = info.fields.iter().map(|field| {
                let value = match view.field(slot, field) {
                    Place::Scalar { slot, kind } => text(view.table, kind, view.read(slot)),
                    _ => "unused".into(),
                };
                (field.name.clone(), value)
            });
            EntityComponent {
                component,
                name: info.name.clone(),
                fields: fields.collect(),
            }
        })
        .collect()
}

fn query(view: View<'_>, info: &QueryInfo) -> Query {
    let name = |c: u16| &view.component_info(c.into()).name;
    let with = info.with.iter().map(|part| {
        let mutable = if part.mutable { "mut " } else { "" };
        format!("{mutable}{}", name(part.component))
    });
    let without = info.without.iter().map(|&c| format!("!{}", name(c)));
    let parts: Vec<String> = with.chain(without).collect();
    let matches = live(view).filter(|&slot| {
        let has = |c: u16| view.has(slot, c.into());
        info.with.iter().all(|p| has(p.component)) && !info.without.iter().any(|&c| has(c))
    });
    Query {
        text: format!("({})", parts.join(", ")),
        line: info.at.line,
        matches: matches.count() as u32,
    }
}
