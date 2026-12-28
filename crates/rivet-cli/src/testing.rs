//! `rivet test`: the tests of a project, and games that play without a window.

use rivet_machine::Machine;
use rivet_machine::headless::{self, Options, Screenshot};
use rivet_machine::script::Script;
use rivet_pc::debug::{Report, TestOptions, Watched};
use rivet_project::{Project, Target, run_tests};
use std::time::Instant;

use crate::args::Args;
use crate::{Outcome, game, listed};

/// Ten seconds.
const DEFAULT_FRAMES: u32 = 600;

/// Runs the tests, or plays the game if an option asks for that.
pub fn test(project: &Project, args: &Args) -> Outcome {
    if args.plays() {
        return play(project, args);
    }
    let begin = Instant::now();
    let image = project.build_tests().map_err(|mut problems| {
        if !project.has_tests() {
            let play = "`rivet test --frames 600` plays the game without a window";
            problems.extend([rivet_project::Problem::general(play)]);
        }
        listed(problems)
    })?;
    let built = begin.elapsed();
    let options = TestOptions {
        watch: args.watch.clone(),
        ..TestOptions::default()
    };
    options
        .watch
        .iter()
        .try_for_each(|path| image.watches(path))?;
    let reports = run_tests(&image, args.filter.as_deref(), &options);
    if reports.is_empty() {
        let filter = args.filter.as_deref().unwrap_or_default();
        return Err(match image.tests().len() {
            0 => "there is no test in the folder `tests`".into(),
            all => format!("none of the {all} tests has \"{filter}\" in its name").into(),
        });
    }
    for report in &reports {
        println!("{report}");
    }
    let failed = reports.iter().filter(|r| r.failure.is_some()).count();
    let summary = summary(&reports, failed);
    let ran = begin.elapsed() - built;
    println!("{summary}; built in {built:.2?}, ran in {ran:.2?}");
    if failed > 0 {
        let names = reports.iter().filter(|r| r.failure.is_some());
        let names: Vec<String> = names.map(|r| format!("    {}", r.name)).collect();
        return Err(format!("failed:\n{}", names.join("\n")).into());
    }
    Ok(())
}

fn summary(reports: &[Report], failed: usize) -> String {
    let frames: u64 = reports.iter().map(|r| u64::from(r.frames)).sum();
    let passed = reports.len() - failed;
    format!("{passed} passed, {failed} failed, {frames} frames")
}

/// Plays the game without a window, with the buttons of a script.
fn play(project: &Project, args: &Args) -> Outcome {
    let script = match &args.script {
        Some(path) => Script::parse(&std::fs::read_to_string(path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?,
        None => Script::default(),
    };
    let shots = args.shots.iter().cloned();
    let options = Options {
        frames: args.frames.unwrap_or(DEFAULT_FRAMES),
        script,
        screenshots: shots
            .map(|(frame, path)| Screenshot { frame, path })
            .collect(),
        wav: args.wav.clone(),
    };
    let (target, mut machine) = player(project, args)?;
    let report = headless::run(machine.as_mut(), &options)?;
    for line in report.log {
        println!("{line}");
    }
    eprintln!("ran {} frames on {}", report.frames, target.title());
    Ok(())
}

/// The machine with the game, which tells the values to watch if there are any.
fn player(project: &Project, args: &Args) -> Outcome<(Target, Box<dyn Machine>)> {
    if args.watch.is_empty() {
        let (target, game) = game(project, args)?;
        return Ok((target, game.machine()?));
    }
    let target = args.target(&project.manifest.targets)?;
    if target.is_console() {
        return Err(format!("--watch works on the PC, not on the {}", target.title()).into());
    }
    let image = project.build_debug().map_err(listed)?;
    Ok((target, Box::new(Watched::new(image, &args.watch)?)))
}
