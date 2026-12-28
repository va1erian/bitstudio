//! Checking the project while it is typed.

use super::{Job, guarded, internal};
use crate::model::complete::Index;
use crate::model::document::read_text;
use crate::model::files;
use bitstudio_sound::Book;
use rivet_compiler::is_sound_file;
use rivet_project::{Problem, Project, Target, Unsaved};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What to check.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckRequest {
    /// Told back with the result, to drop results of older text.
    pub generation: u64,
    /// The project's folder.
    pub root: PathBuf,
    /// The machine to check for.
    pub target: Target,
    /// The open files.
    pub unsaved: Unsaved,
}

/// What was found.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckResult {
    /// The request's generation.
    pub generation: u64,
    /// Everything wrong with the project.
    pub problems: Vec<Problem>,
    /// The names its sources declare, for completion.
    pub index: Index,
    /// Its songs and effects.
    pub book: Book,
}

impl Job for CheckRequest {
    type Outcome = CheckResult;
    const ROLE: &'static str = "check";

    fn run(&self) -> CheckResult {
        run(self)
    }

    fn broken(&self, why: &str) -> CheckResult {
        CheckResult {
            generation: self.generation,
            problems: vec![internal(why)],
            index: Index::default(),
            book: Book::default(),
        }
    }
}

/// Checks the project.
fn run(request: &CheckRequest) -> CheckResult {
    let outcome = guarded(|| {
        let project = Project::open(&request.root).map_err(|p| vec![p])?;
        // The files of other machines are checked too: they are written on this one.
        let machines = project.machines_from(request.target).map_err(|p| vec![p])?;
        for target in machines {
            project.check(target, &request.unsaved)?;
        }
        // A mistake of the tests does not keep the game from being built: `rivet test` tells
        // of it. What is not used is only known without one.
        Ok(project.warnings(&request.unsaved).unwrap_or_default())
    });
    let mut problems = outcome.unwrap_or_else(|errors| errors);
    let index = guarded(|| Ok(index(request))).unwrap_or_else(|failed| {
        problems.extend(failed);
        Index::default()
    });
    // Why there are no sources is among the problems already.
    let book = guarded(|| Ok(book(request).unwrap_or_default()));
    let book = book.unwrap_or_else(|failed| {
        problems.extend(failed);
        Book::default()
    });
    CheckResult {
        generation: request.generation,
        problems,
        index,
        book,
    }
}

/// The songs and effects of the sources, as they are in the editors.
fn book(request: &CheckRequest) -> Result<Book, Problem> {
    let project = Project::open(&request.root)?;
    let sources = project.sources(request.target, &request.unsaved)?;
    let kind = project.manifest.targets.kind();
    Ok(Book::read(kind, &sources, &project.files(&request.unsaved)))
}

/// The names declared by the sources, as they are in the editors.
fn index(request: &CheckRequest) -> Index {
    let sources = sources(request);
    let sources = sources.iter().map(|(n, t)| (n.as_str(), t.as_str()));
    Index::build(request.target.kind(), sources)
}

/// The names and texts of the sources, as they are in the editors. What cannot
/// be read is left out.
pub fn sources(request: &CheckRequest) -> Vec<(String, String)> {
    let source = |name: &str| name.ends_with(".rv") || is_sound_file(name);
    files::scan_folder(&request.root, "src")
        .unwrap_or_default()
        .0
        .into_iter()
        .filter(|node| !node.folder && source(&node.name))
        .filter_map(|node| {
            let text = match request.unsaved.get(&node.name) {
                Some(bytes) => String::from_utf8(bytes.clone()).ok(),
                None => read_text(&request.root, &node.name).ok(),
            };
            // The editors leave it out too, so columns agree.
            let text = text?.trim_start_matches('\u{feff}').to_owned();
            Some((node.name, text))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use rivet_project::TEMPLATES;

    #[test]
    fn unsaved_text_is_checked() {
        let folder = TempFolder::new("check");
        TEMPLATES[0].create(folder.path(), "T").unwrap();
        let request = |generation, text: &str| CheckRequest {
            generation,
            root: folder.path().to_owned(),
            target: Target::Pc,
            unsaved: Unsaved::from([("src/main.rv".to_owned(), text.as_bytes().to_vec())]),
        };
        let result = run(&request(1, "on start { nope(); }"));
        assert_eq!(result.generation, 1);
        let place = result.problems[0].place.as_ref().unwrap();
        assert_eq!((place.file.as_str(), place.line), ("src/main.rv", 1));
        let result = run(&request(2, "on start { }"));
        assert!(result.problems.is_empty(), "{:?}", result.problems);
        let result = run(&request(3, "fn idle() { } on start { }"));
        let [warning] = &result.problems[..] else {
            panic!("{:?}", result.problems);
        };
        assert!(!warning.is_error() && warning.message.contains("`idle`"));
    }
}
