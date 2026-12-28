//! The tests of a project, which are written in Rivet in the folder `tests`.

use std::io;
use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use rivet_compiler::{Source, is_sound_file};
use rivet_pc::debug::{Report, TestImage, TestOptions, build_tests};

use crate::{MANIFEST, Problem, Project, Target, Unsaved, list};

/// The folder of the tests.
pub const TESTS: &str = "tests";

impl Project {
    /// Whether the project has files of tests. A folder that cannot be read may have some, and
    /// reading them says what is wrong with it.
    pub fn has_tests(&self) -> bool {
        self.test_names().map_or(true, |names| !names.is_empty())
    }

    /// The names of the files with tests, in no order.
    fn test_names(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        let folder = self.root.join(TESTS);
        if folder.is_dir() {
            list(&folder, TESTS, &mut names)?;
        }
        Ok(names)
    }

    /// Checks the game together with its tests, if it has some, and gives what the project
    /// declares and neither of them uses. That is the same for all machines.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with the game or its tests.
    pub fn warnings(&self, unsaved: &Unsaved) -> Result<Vec<Problem>, Vec<Problem>> {
        let (target, sources, first) = if self.has_tests() {
            self.tested_sources(unsaved)?
        } else {
            let sources = self.sources(unsaved).map_err(|p| vec![p])?;
            let first = sources.len();
            (self.manifest.targets.first(), sources, first)
        };
        let unused = self.compiled_from(&sources, target, unsaved, |sources, files, options| {
            rivet_compiler::unused(sources, first, files, options)
        })?;
        let unused = Problem::placed(unused, &sources).into_iter();
        Ok(unused.map(Problem::warning).collect())
    }

    /// Builds the game on disk together with its tests, in memory, for the PC.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with them, or that there are none.
    pub fn build_tests(&self) -> Result<TestImage, Vec<Problem>> {
        let pc = self.manifest.targets.kind().pc();
        self.compiled_tests(&Unsaved::new(), |program, info, tests| {
            build_tests(&program, info, tests).map_err(|e| vec![Problem::backend(pc, &e)])
        })
    }

    fn compiled_tests<T>(
        &self,
        unsaved: &Unsaved,
        then: impl FnOnce(
            rivet_mir::Program,
            rivet_mir::debug::DebugInfo,
            rivet_mir::testing::Tests,
        ) -> Result<T, Vec<Problem>>,
    ) -> Result<T, Vec<Problem>> {
        let (pc, sources, first) = self.tested_sources(unsaved)?;
        let (program, info, tests) =
            self.compiled_from(&sources, pc, unsaved, |sources, files, options| {
                rivet_compiler::compile_tests(sources, first, files, options)
            })?;
        then(program, info, tests)
    }

    /// What to compile for the tests: the machine they run on, the sources of the game and
    /// then its tests, and where those begin.
    pub(crate) fn tested_sources(
        &self,
        unsaved: &Unsaved,
    ) -> Result<(Target, Vec<Source>, usize), Vec<Problem>> {
        let pc = self.manifest.targets.kind().pc();
        if !self.manifest.targets.list().contains(&pc) {
            let id = pc.id();
            let message = format!("{MANIFEST}: tests run on the PC, and the project is not for it");
            let help = format!("add \"{id}\" to its `targets`");
            return Err(vec![Problem::general(message).help(help)]);
        }
        let mut sources = self.sources(unsaved).map_err(|p| vec![p])?;
        let first = sources.len();
        sources.extend(self.test_sources(unsaved).map_err(|p| vec![p])?);
        Ok((pc, sources, first))
    }

    /// The files with tests, by name.
    fn test_sources(&self, unsaved: &Unsaved) -> Result<Vec<Source>, Problem> {
        let mut names = self
            .test_names()
            .map_err(|e| Problem::general(format!("cannot read the folder `{TESTS}`: {e}")))?;
        if names.is_empty() {
            let help = format!("write them in the folder `{TESTS}`, such as `{TESTS}/main.rv`");
            return Err(Problem::general("the project has no tests").help(help));
        }
        if let Some(name) = names.iter().find(|name| is_sound_file(name)) {
            let message = format!("{name}: tests cannot have sounds of their own");
            let help = "sounds are a part of the game, in the folder `src`";
            return Err(Problem::general(message).help(help));
        }
        names.sort();
        self.read(names, unsaved)
    }
}

/// Runs the tests whose names contain `filter`, in either case, and all without one. They
/// run at the same time, on as many threads as the computer has, each in a game of its own;
/// the reports are in source order.
pub fn run_tests(image: &TestImage, filter: Option<&str>, options: &TestOptions) -> Vec<Report> {
    let filter = filter.unwrap_or_default().to_lowercase();
    let wanted = |name: &str| name.to_lowercase().contains(&filter);
    let tests = image.tests().iter().filter(|test| wanted(&test.name));
    let tests: Vec<_> = tests.collect();
    let next = AtomicUsize::new(0);
    // Each thread takes the next test when it is done with one, as some take much longer.
    let work = || {
        let mut done = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(test) = tests.get(index) else {
                return done;
            };
            done.push((index, image.run(test, options)));
        }
    };
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let mut reports: Vec<(usize, Report)> = thread::scope(|scope| {
        let others: Vec<_> = (1..threads.min(tests.len()))
            .map(|_| scope.spawn(work))
            .collect();
        let mut reports = work();
        for other in others {
            match other.join() {
                Ok(done) => reports.extend(done),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        reports
    });
    reports.sort_by_key(|(index, _)| *index);
    reports.into_iter().map(|(_, report)| report).collect()
}
