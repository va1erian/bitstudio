//! The tests of a project, which are written in Rivet in the folder `tests`, and its tours,
//! which are tests that take pictures.

use std::io;
use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use rivet_compiler::{Source, is_sound_file};
use rivet_machine::Panorama;
use rivet_mir::testing::Test;
use rivet_pc::debug::{Report, TestImage, TestOptions, build_tests};

use crate::{MANIFEST, Problem, Project, Target, Unsaved, list};

/// The folder of the tests.
pub const TESTS: &str = "tests";
/// The folder of the tours: tests that go through the game and take pictures with `shot`.
pub const TOURS: &str = "tours";

impl Project {
    /// Whether the project has files of tests. A folder that cannot be read may have some, and
    /// reading them says what is wrong with it.
    pub fn has_tests(&self) -> bool {
        self.has_any(TESTS)
    }

    /// The same for the folder `tests` or `tours`.
    pub(crate) fn has_any(&self, tests: &str) -> bool {
        self.names_in(tests).map_or(true, |names| !names.is_empty())
    }

    /// The names of the files in the folder `tests` or `tours`, in no order.
    fn names_in(&self, tests: &str) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        let folder = self.root.join(tests);
        if folder.is_dir() {
            list(&folder, tests, &mut names)?;
        }
        Ok(names)
    }

    /// Builds the game on disk together with its tests, in memory, for the PC.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with them, or that there are none.
    pub fn build_tests(&self) -> Result<TestImage, Vec<Problem>> {
        self.build_with(TESTS)
    }

    /// The same for its tours, which are for [`run_tours`].
    ///
    /// # Errors
    ///
    /// Those of [`Project::build_tests`].
    pub fn build_tours(&self) -> Result<TestImage, Vec<Problem>> {
        self.build_with(TOURS)
    }

    fn build_with(&self, tests: &str) -> Result<TestImage, Vec<Problem>> {
        let pc = self.manifest.targets.kind().pc();
        self.compiled_tests(tests, &Unsaved::new(), |program, info, tests| {
            build_tests(&program, info, tests).map_err(|e| vec![Problem::backend(pc, &e)])
        })
    }

    fn compiled_tests<T>(
        &self,
        tests: &str,
        unsaved: &Unsaved,
        then: impl FnOnce(
            rivet_mir::Program,
            rivet_mir::debug::DebugInfo,
            rivet_mir::testing::Tests,
        ) -> Result<T, Vec<Problem>>,
    ) -> Result<T, Vec<Problem>> {
        let (pc, sources, first) = self.tested_sources(tests, unsaved)?;
        let (program, info, tests) =
            self.compiled_from(&sources, pc, unsaved, |sources, files, options| {
                rivet_compiler::compile_tests(sources, first, files, options)
            })?;
        then(program, info, tests)
    }

    /// What to compile for the tests in the folder `tests`: the machine they run on, the
    /// sources of the game and then its tests, and where those begin.
    pub(crate) fn tested_sources(
        &self,
        tests: &str,
        unsaved: &Unsaved,
    ) -> Result<(Target, Vec<Source>, usize), Vec<Problem>> {
        let pc = self.manifest.targets.kind().pc();
        if !self.manifest.targets.list().contains(&pc) {
            let id = pc.id();
            let message =
                format!("{MANIFEST}: {tests} run on the PC, and the project is not for it");
            let help = format!("add \"{id}\" to its `targets`");
            return Err(vec![Problem::general(message).help(help)]);
        }
        let mut sources = self.sources(pc, unsaved).map_err(|p| vec![p])?;
        let first = sources.len();
        sources.extend(self.test_sources(tests, unsaved).map_err(|p| vec![p])?);
        Ok((pc, sources, first))
    }

    /// The files with tests, by name.
    fn test_sources(&self, tests: &str, unsaved: &Unsaved) -> Result<Vec<Source>, Problem> {
        let mut names = self
            .names_in(tests)
            .map_err(|e| Problem::general(format!("cannot read the folder `{tests}`: {e}")))?;
        if names.is_empty() {
            let help = format!("write them in the folder `{tests}`, such as `{tests}/main.rv`");
            return Err(Problem::general(format!("the project has no {tests}")).help(help));
        }
        if let Some(name) = names.iter().find(|name| is_sound_file(name)) {
            let message = format!("{name}: {tests} cannot have sounds of their own");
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
    run_all(image, filter, |test| image.run(test, options))
}

/// Runs tours as [`run_tests`] does tests, and puts together what each has taken pictures of.
pub fn run_tours(
    image: &TestImage,
    filter: Option<&str>,
    options: &TestOptions,
) -> Vec<(Report, Panorama)> {
    run_all(image, filter, |test| {
        let mut seen = Panorama::default();
        let report = image.run_seen(test, options, &mut |shot| {
            seen.add(shot.at, shot.size, shot.pixels);
        });
        (report, seen)
    })
}

fn run_all<T: Send>(
    image: &TestImage,
    filter: Option<&str>,
    run: impl Fn(&Test) -> T + Sync,
) -> Vec<T> {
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
            done.push((index, run(test)));
        }
    };
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let mut reports: Vec<(usize, T)> = thread::scope(|scope| {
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
