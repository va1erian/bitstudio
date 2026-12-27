//! What a project is made for.

use rivet_mir::{Kind, Target};

/// The kind of a project and its machines, which all belong to that kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Targets {
    kind: Kind,
    /// Not empty, each once, in the order of [`Kind::targets`].
    list: Vec<Target>,
}

impl Targets {
    /// All machines of a kind.
    pub fn all(kind: Kind) -> Targets {
        Targets {
            kind,
            list: kind.targets().to_vec(),
        }
    }

    /// The machines of `kind` that are in `wanted`, or `None` if there are none.
    pub fn only(kind: Kind, wanted: &[Target]) -> Option<Targets> {
        let machines = kind.targets().iter().copied();
        let list: Vec<Target> = machines.filter(|t| wanted.contains(t)).collect();
        (!list.is_empty()).then_some(Targets { kind, list })
    }

    /// What the project is made for.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The machines, in the order tools list them.
    pub fn list(&self) -> &[Target] {
        &self.list
    }

    /// The machine that tools begin with: the PC, if it is one of them.
    pub fn first(&self) -> Target {
        self.list[0]
    }

    /// Whether they are all machines of the kind.
    pub(crate) fn are_all(&self) -> bool {
        self.list == self.kind.targets()
    }

    /// The machine named `id` on command lines and in manifests.
    ///
    /// # Errors
    ///
    /// That the project is not for it, with the machines it is for.
    pub fn named(&self, id: &str) -> Result<Target, String> {
        let found = self.kind.target(id).filter(|t| self.list.contains(t));
        found.ok_or_else(|| {
            format!(
                "this project is not for `{id}`, but for {}",
                ids(&self.list)
            )
        })
    }
}

/// The names of some machines, for a message.
pub(crate) fn ids(targets: &[Target]) -> String {
    let ids: Vec<String> = targets.iter().map(|t| format!("`{}`", t.id())).collect();
    ids.join(", ")
}
