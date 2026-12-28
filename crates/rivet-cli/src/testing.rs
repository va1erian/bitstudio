//! `rivet test`: the tests of a project, and games that play without a window.

use rivet_machine::headless::{self, Options, Report, Screenshot};
use rivet_machine::script::Script;
use rivet_machine::{Machine, MachineError};
use rivet_pc::debug::{self, TestOptions, Watched};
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

fn summary(reports: &[debug::Report], failed: usize) -> String {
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
    let (log, ran) = run(machine.as_mut(), &options);
    for line in log {
        println!("{line}");
    }
    let report = ran?;
    eprintln!("ran {} frames on {}", report.frames, target.title());
    Ok(())
}

/// Runs a game, and gives what it logged also if it fails.
fn run(
    machine: &mut dyn Machine,
    options: &Options,
) -> (Vec<String>, Result<Report, MachineError>) {
    match headless::run(machine, options) {
        Ok(mut report) => (std::mem::take(&mut report.log), Ok(report)),
        Err(error) => (machine.take_log(), Err(error)),
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_pc::debug::Path;
    use rivet_project::{MANIFEST, Project};

    /// The last thing before a failure is what one looks for.
    #[test]
    fn a_game_that_fails_has_told_its_values() {
        let id = std::process::id();
        let folder = std::env::temp_dir().join(format!("rivet-played-{id}"));
        let game = "let mut n: i16 = 0; let mut list: [i16; 2] = [0; 2];
            system fill { log(7); n += 1; list[n] = 1; }";
        std::fs::create_dir_all(folder.join("src")).expect("it is made");
        std::fs::write(folder.join(MANIFEST), "title = \"T\"").expect("written");
        std::fs::write(folder.join("src/main.rv"), game).expect("written");
        let built = Project::open(&folder).map(|project| project.build_debug());
        std::fs::remove_dir_all(&folder).expect("it is removed");
        let image = built.expect("a project").expect("it builds");
        let watch = [Path::parse("n").expect("a path")];
        let mut machine = Watched::new(image, &watch).expect("there is an n");
        let options = Options {
            frames: 9,
            ..Options::default()
        };
        let (log, ran) = run(&mut machine, &options);
        assert!(ran.is_err());
        let told = [
            "frame 0: n = 0",
            "7",
            "frame 1: n = 1",
            "7",
            "frame 2: n = 2",
        ];
        assert_eq!(log, told);
    }
}
