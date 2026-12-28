//! `rivet check`: what is wrong with a project, for people or as JSON.

use rivet_project::{Problem, Project, Target, Unsaved};
use serde::Serialize;
use std::io::{self, Write};
use std::process::ExitCode;

use crate::args::Args;
use crate::{Outcome, folder, listed};

/// A problem as `--json` writes it. The guide describes it, in `checking.md`.
#[derive(Serialize)]
struct Line<'a> {
    severity: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<&'static str>,
    #[serde(flatten)]
    place: Option<Range<'a>>,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<&'a str>,
}

#[derive(Serialize)]
struct Range<'a> {
    file: &'a str,
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
}

/// What is wrong with a project.
#[derive(Default)]
struct Found {
    /// The first machine of the project that has these problems, if it opens at all.
    target: Option<Target>,
    problems: Vec<Problem>,
}

/// Checks the project of a command line. The program fails if there are problems.
pub fn check(args: &Args) -> Outcome<ExitCode> {
    let found = find(args);
    if args.json {
        write(&found, &mut io::stdout().lock())?;
        return Ok(if found.problems.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    if !found.problems.is_empty() {
        return Err(listed(found.problems));
    }
    println!("no problems");
    Ok(ExitCode::SUCCESS)
}

/// The problems of the first machine that has some, or of the tests.
fn find(args: &Args) -> Found {
    let project = match Project::open(folder(args)) {
        Ok(project) => project,
        Err(problem) => {
            return Found {
                target: None,
                problems: vec![problem],
            };
        }
    };
    let all = &project.manifest.targets;
    for &target in all.list() {
        if let Err(problems) = project.check(target, &Unsaved::new()) {
            return Found {
                target: Some(target),
                problems,
            };
        }
    }
    if project.has_tests()
        && let Err(problems) = project.check_tests(&Unsaved::new())
    {
        return Found {
            target: Some(all.kind().pc()),
            problems,
        };
    }
    Found::default()
}

fn write(found: &Found, out: &mut impl Write) -> io::Result<()> {
    for problem in &found.problems {
        let place = problem.place.as_ref().map(|place| Range {
            file: &place.file,
            line: place.line,
            column: place.column,
            end_line: place.end_line,
            end_column: place.end_column,
        });
        let line = Line {
            severity: "error",
            target: found.target.map(Target::id),
            place,
            message: &problem.message,
            help: problem.help.as_deref(),
        };
        writeln!(out, "{}", serde_json::to_string(&line)?)?;
    }
    Ok(())
}
