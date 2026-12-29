//! What is hardly meant in a project: what it declares and nothing uses, on whatever machine,
//! and figures that lack a movement.

use std::collections::HashSet;

use rivet_compiler::Source;
use rivet_syntax::TokenKind;

use crate::{Problem, Project, TESTS, TOURS, Target, Unsaved};

/// What one machine's sources have that is of no use there, or does not go together.
struct Found {
    sources: Vec<Source>,
    unused: Vec<Problem>,
    /// Figures that are to do what they cannot.
    unable: Vec<Problem>,
}

impl Found {
    fn has(&self, file: &str) -> bool {
        self.sources.iter().any(|source| source.name == file)
    }
}

impl Project {
    /// Checks the game together with its tests and with its tours, if it has some, and gives
    /// what the project declares and none of them uses, on any machine that has the file, and
    /// which figures some machine makes do what they do not have.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with the game, its tests or its tours.
    pub fn warnings(&self, unsaved: &Unsaved) -> Result<Vec<Problem>, Vec<Problem>> {
        let mut first = self.manifest.targets.first();
        let (mut all, mut tested) = (Vec::new(), HashSet::new());
        for folder in [TESTS, TOURS].into_iter().filter(|name| self.has_any(name)) {
            let (pc, sources, first_test) = self.tested_sources(folder, unsaved)?;
            first = pc;
            tested.extend(words(&sources[first_test..]));
            all.push(self.found(pc, sources, first_test, unsaved)?);
        }
        if all.is_empty() {
            let sources = self.sources(first, unsaved).map_err(|p| vec![p])?;
            let count = sources.len();
            all.push(self.found(first, sources, count, unsaved)?);
        }
        let machines = self.machines_from(first).map_err(|p| vec![p])?;
        for &target in &machines[1..] {
            let sources = self.sources(target, unsaved).map_err(|p| vec![p])?;
            let count = sources.len();
            let mut found = self.found(target, sources, count, unsaved)?;
            // Tests run on the PC. What they name, they may use in this version too. Of a file
            // that the PC has as well, it is known there.
            let (sources, first) = (&found.sources, &all[0]);
            found.unused.retain(|problem| {
                let is_known = problem.place.as_ref().is_some_and(|at| first.has(&at.file));
                is_known || !tested.contains(name_in(problem, sources))
            });
            all.push(found);
        }
        let mut left = everywhere(&all);
        for problem in all.into_iter().flat_map(|found| found.unable) {
            if !left.contains(&problem) {
                left.push(problem);
            }
        }
        Ok(left)
    }

    /// What there is to say of `sources`, of which those from `first_test` on are tests.
    fn found(
        &self,
        target: Target,
        sources: Vec<Source>,
        first_test: usize,
        unsaved: &Unsaved,
    ) -> Result<Found, Vec<Problem>> {
        let warnings =
            self.compiled_from(&sources, target, unsaved, |sources, files, options| {
                rivet_compiler::warnings(sources, first_test, files, options)
            })?;
        let placed = |found| {
            let placed = Problem::placed(found, &sources).into_iter();
            placed.map(Problem::warning).collect()
        };
        Ok(Found {
            unused: placed(warnings.unused),
            unable: placed(warnings.unable),
            sources,
        })
    }
}

/// The names in some sources.
fn words(sources: &[Source]) -> HashSet<String> {
    let mut words = HashSet::new();
    for source in sources {
        let (tokens, _) = rivet_syntax::lex(0, &source.text);
        let names = tokens.iter().filter(|t| t.kind == TokenKind::Ident);
        words.extend(names.map(|token| token.text.to_owned()));
    }
    words
}

/// The name that a warning is about.
fn name_in<'a>(problem: &Problem, sources: &'a [Source]) -> &'a str {
    let name = problem.place.as_ref().and_then(|place| {
        let source = sources.iter().find(|source| source.name == place.file)?;
        source.text.get(place.start..place.end)
    });
    name.unwrap_or_default()
}

/// The warnings that all machines have which have the file, each once.
fn everywhere(all: &[Found]) -> Vec<Problem> {
    let mut left: Vec<Problem> = Vec::new();
    for problem in all.iter().flat_map(|found| &found.unused) {
        let is_told = |found: &Found| match &problem.place {
            Some(place) => !found.has(&place.file) || found.unused.contains(problem),
            None => true,
        };
        if all.iter().all(is_told) && !left.contains(problem) {
            left.push(problem.clone());
        }
    }
    left
}
