//! Files for certain machines: `veil.snes.rv` takes the place of `veil.rv` on a Super
//! Nintendo, and `gfx/roofs.snes.png` that of `gfx/roofs.png`.

mod pictures;

use std::collections::BTreeMap;

use rivet_compiler::{Files, Source};
use rivet_mir::{Kind, Target};

use crate::problem::Place;
use crate::targets::ids;
use crate::{Problem, Project, Unsaved, list};

/// The source that has no versions: it is where a reader begins.
const MAIN: &str = "src/main.rv";

/// A file, or several for different machines.
struct Group {
    /// The file for all other machines, if there is one.
    default: Option<String>,
    /// Those for certain machines, by name.
    named: Vec<(String, Vec<Target>)>,
}

impl Group {
    fn name_for(&self, target: Target) -> Option<&String> {
        let mut named = self.named.iter();
        let named = named.find(|(_, targets)| targets.contains(&target));
        named.map(|(name, _)| name).or(self.default.as_ref())
    }
}

/// Files of a project, all sources or some others, with their versions.
pub(crate) struct Versions {
    /// By the name of the file for all machines, whether it is there or not, `src/main.rv`
    /// first.
    groups: BTreeMap<(bool, String), Group>,
}

/// The name of a file without its machines, and those.
fn parts(kind: Kind, name: &str) -> Result<(String, Vec<Target>), Problem> {
    let (base, words) = rivet_files::versions::parts(name);
    let mut targets = Vec::new();
    for word in words {
        let known = kind.target(word).ok_or_else(|| {
            let help = format!(
                "between the dots are the machines that a file is for, of {}",
                ids(kind.targets())
            );
            at(name, format!("there is no machine `{word}`")).help(help)
        })?;
        if targets.contains(&known) {
            return Err(at(name, format!("the name has `{word}` twice")));
        }
        targets.push(known);
    }
    if base == MAIN && !targets.is_empty() {
        let help = "move what differs into a file of its own, and call it from `main.rv`";
        return Err(at(name, "`main.rv` is the same for all machines").help(help));
    }
    Ok((base, targets))
}

/// A problem of a file as a whole.
fn at(name: &str, message: impl Into<String>) -> Problem {
    Problem {
        place: Some(Place::start_of(name)),
        ..Problem::general(message)
    }
}

impl Versions {
    fn read(names: Vec<String>, project: &Project) -> Result<Versions, Problem> {
        let kind = project.manifest.targets.kind();
        let mut groups: BTreeMap<(bool, String), Group> = BTreeMap::new();
        for name in names {
            let (base, targets) = parts(kind, &name)?;
            let group = groups.entry((base != MAIN, base)).or_insert(Group {
                default: None,
                named: Vec::new(),
            });
            if targets.is_empty() {
                group.default = Some(name);
                continue;
            }
            for (other, taken) in &group.named {
                if let Some(target) = targets.iter().find(|target| taken.contains(target)) {
                    let message = format!("{other} is for `{}` already", target.id());
                    return Err(at(&name, message));
                }
            }
            group.named.push((name, targets));
        }
        for ((_, base), group) in &groups {
            let mut targets = project.manifest.targets.list().iter();
            let without = targets.find(|target| group.name_for(**target).is_none());
            if let (Some(target), Some((name, _))) = (without, group.named.first()) {
                let id = target.id();
                let message = format!("there is no version of this for `{id}`");
                let help = format!("add {base} for all machines that have none of their own");
                return Err(at(name, message).help(help));
            }
        }
        Ok(Versions { groups })
    }

    /// The names of the files for `target`, in their order.
    pub fn names_for(&self, target: Target) -> Vec<String> {
        let names = self.groups.values().filter_map(|g| g.name_for(target));
        names.cloned().collect()
    }

    /// The names of the versions that any of `targets` has, with the one for all others first,
    /// for each file that has several.
    fn versions(&self, targets: &[Target]) -> Vec<Vec<String>> {
        let versions = self.groups.values().map(|group| {
            let named = group.named.iter().map(|(name, _)| name);
            let all = group.default.iter().chain(named);
            let is_used = |name: &&String| {
                let mut targets = targets.iter();
                targets.any(|target| group.name_for(*target) == Some(*name))
            };
            all.filter(is_used).cloned().collect()
        });
        versions.filter(|names: &Vec<_>| names.len() > 1).collect()
    }
}

impl Project {
    /// What is in `src`, by machine.
    pub(crate) fn listed(&self) -> Result<Versions, Problem> {
        let mut names = Vec::new();
        list(&self.root.join("src"), "src", &mut names)
            .map_err(|e| Problem::general(format!("cannot read the folder `src`: {e}")))?;
        names.sort();
        Versions::read(names, self)
    }

    /// The names of the sources that a game for `target` is made of, in their order.
    ///
    /// # Errors
    ///
    /// When they cannot be listed, or their names are wrong about machines.
    pub fn source_names(&self, target: Target) -> Result<Vec<String>, Problem> {
        Ok(self.listed()?.names_for(target))
    }

    /// `first`, and then as many more of the project's machines as it takes to see every
    /// source: only one of those that have the same.
    ///
    /// # Errors
    ///
    /// Those of [`Project::source_names`].
    pub fn machines_from(&self, first: Target) -> Result<Vec<Target>, Problem> {
        let sources = self.listed()?;
        let mut seen = vec![sources.names_for(first)];
        let mut machines = vec![first];
        for &target in self.manifest.targets.list() {
            let names = sources.names_for(target);
            if !seen.contains(&names) {
                seen.push(names);
                machines.push(target);
            }
        }
        Ok(machines)
    }

    /// The machine to look at the file `name` for: `chosen`, unless it is a source or a
    /// picture that this one does not have.
    pub fn machine_of(&self, name: &str, chosen: Target) -> Target {
        let is_source = name.starts_with("src/")
            && (name.ends_with(".rv") || rivet_compiler::is_sound_file(name));
        let files = if is_source {
            self.listed()
        } else if pictures::is_picture(name) {
            self.pictures(&rivet_files::versions::parts(name).0)
        } else {
            return chosen;
        };
        let Ok(files) = files else {
            return chosen;
        };
        let has = |target: &Target| files.names_for(*target).iter().any(|n| n == name);
        let targets = self.manifest.targets.list().iter().copied();
        let mut targets = std::iter::once(chosen).chain(targets);
        targets.find(has).unwrap_or(chosen)
    }

    /// The files of the project for `target`, with the versions that sources have for its
    /// machines, as the compiler compares them. What cannot be read is left out, and reported
    /// where it is compiled.
    pub(crate) fn versioned<'a>(
        &'a self,
        target: Target,
        unsaved: &'a Unsaved,
    ) -> Versioned<'a, impl Files + 'a> {
        let targets = self.manifest.targets.list();
        let (groups, programs) = self.listed().map_or_else(
            |_| (Vec::new(), Vec::new()),
            |sources| {
                let programs = targets.iter().map(|target| sources.names_for(*target));
                (sources.versions(targets), programs.collect())
            },
        );
        let groups = groups.into_iter();
        let groups = groups.filter_map(|names| self.read(names, unsaved).ok());
        Versioned {
            project: self,
            target,
            files: self.files(unsaved),
            groups: groups.collect(),
            programs,
        }
    }
}

/// The files of a project for one of its machines, with the versions of its sources.
pub(crate) struct Versioned<'a, F> {
    project: &'a Project,
    target: Target,
    files: F,
    groups: Vec<Vec<Source>>,
    /// The names of the sources of each machine's program.
    programs: Vec<Vec<String>>,
}

impl<F: Files> Files for Versioned<'_, F> {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        self.files.read(&self.picture(path)?)
    }

    fn version(&self, path: &str) -> Option<String> {
        self.picture(path).ok().filter(|version| version != path)
    }

    fn versions(&self, name: &str) -> Vec<Source> {
        let mut groups = self.groups.iter();
        let group = groups.find(|group| group.iter().any(|source| source.name == name));
        group.cloned().unwrap_or_default()
    }

    fn together(&self, one: &str, other: &str) -> bool {
        let has = |names: &Vec<String>, name: &str| names.iter().any(|n| n == name);
        let mut programs = self.programs.iter();
        programs.any(|names| has(names, one) && has(names, other))
    }
}
