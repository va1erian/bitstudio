//! The `rivet` command.

mod args;
mod check;
mod map;
mod models;
mod sample;
mod testing;

use args::{Args, USAGE};
use rivet_machine::SaveFile;
use rivet_machine::record::Recorder;
use rivet_machine::window::{SettingsFile, run_window};
use rivet_project::{Game, Kind, Problem, Project, TEMPLATES, Target, Template, Unsaved};
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let run = || execute(&Args::parse(std::env::args().skip(1))?);
    match run() {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &Args) -> Outcome<ExitCode> {
    let done = match args.command.as_str() {
        "new" => new(args),
        "check" => return check::check(args),
        "models" => return models::models(&project(args)?, args),
        "build" => build(&project(args)?, args),
        "size" => sizes(&project(args)?, args),
        "run" => run(&project(args)?, args),
        "test" => testing::test(&project(args)?, args),
        "map" => map::map(&project(args)?, args),
        "sample" => sample::sample(args),
        "emit" => emit(&project(args)?, args),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("there is no command `{other}`; try `rivet help`").into()),
    };
    done.map(|()| ExitCode::SUCCESS)
}

fn project(args: &Args) -> Outcome<Project> {
    Project::open(folder(args)).map_err(|p| p.to_string().into())
}

/// The folder of the project: the current one unless another is given.
fn folder(args: &Args) -> &Path {
    args.folder.as_deref().unwrap_or(Path::new("."))
}

fn listed(problems: Vec<Problem>) -> Box<dyn Error> {
    let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
    lines.join("\n").into()
}

fn new(args: &Args) -> Outcome {
    let folder = args.folder.as_deref().ok_or("name the folder to create")?;
    let template = match &args.template {
        Some(id) => Template::find(id).ok_or(format!("there is no template `{id}`"))?,
        None => &TEMPLATES[0],
    };
    let name = folder.file_name().map(|n| n.to_string_lossy().into_owned());
    let title = args.title.clone().or(name).unwrap_or("My game".into());
    template.create(folder, &title)?;
    println!("created {}", folder.display());
    Ok(())
}

fn build(project: &Project, args: &Args) -> Outcome {
    let all = &project.manifest.targets;
    let mut targets = args.targets(all)?;
    if targets.is_empty() {
        targets = all.list().to_vec();
    }
    if (args.export || args.web) && !targets.contains(&all.kind().pc()) {
        return Err("--export and --web need a project that is for the PC".into());
    }
    for target in targets {
        let game = project.build(target).map_err(listed)?;
        let path = project.output(target);
        let path = game
            .save(&path)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!(
            "{:14} {} ({} bytes)",
            target.title(),
            path.display(),
            game.bytes.len()
        );
        if let Some(footprint) = &game.footprint {
            println!("{:14} {}", "", footprint.summary());
        }
        if !target.is_console() {
            export(&path, &project.manifest.title, args)?;
        }
    }
    Ok(())
}

/// Prints what takes the memories of the consoles.
fn sizes(project: &Project, args: &Args) -> Outcome {
    let all = &project.manifest.targets;
    let mut targets = args.targets(all)?;
    if targets.is_empty() {
        targets = all.list().to_vec();
        targets.retain(|target| target.is_console());
    }
    for target in targets {
        let game = project.build(target).map_err(listed)?;
        println!("{}: {} bytes", target.title(), game.bytes.len());
        for area in game.footprint.iter().flat_map(|f| &f.areas) {
            println!("  {area}");
            for part in &area.parts {
                println!("{:>12}  {}", part.bytes, part.name);
            }
            for remark in &area.remarks {
                println!("{:>12}  {}", remark.value, remark.name);
            }
        }
    }
    Ok(())
}

/// Makes what `--export` and `--web` ask for out of the PC game at `game`.
fn export(game: &Path, title: &str, args: &Args) -> Outcome {
    let beside = std::env::current_exe()?;
    let failed = |player: &Path, e| format!("cannot export with {}: {e}", player.display());
    if args.export {
        let player = beside.with_file_name(rivet_project::player_name());
        let program = rivet_project::export_player(&player, game);
        let program = program.map_err(|e| failed(&player, e))?;
        println!("{:14} {}", "PC program", program.display());
    }
    if args.web {
        let player = beside.with_file_name(rivet_project::WEB_PLAYER);
        let page = rivet_project::export_page(&player, game, title);
        let page = page.map_err(|e| failed(&player, e))?;
        println!("{:14} {}", "Web page", page.display());
    }
    Ok(())
}

/// The one target that a command is for, and its game.
fn game(project: &Project, args: &Args) -> Outcome<(Target, Game)> {
    let target = args.target(&project.manifest.targets)?;
    Ok((target, project.build(target).map_err(listed)?))
}

fn run(project: &Project, args: &Args) -> Outcome {
    let (target, game) = game(project, args)?;
    let machine = game.machine()?;
    let title = format!("{} - {}", project.manifest.title, target.title());
    let scale = args.scale.unwrap_or(3).clamp(1, 8);
    let settings = SettingsFile::at(project.save_file(target).with_extension("settings"));
    match &args.record {
        // A saved game would be missing when the list is played again.
        Some(path) => {
            let mut recorder = Recorder::new(machine, path);
            if target.kind() == Kind::Flat {
                recorder = recorder.without_sticks();
            }
            run_window(Box::new(recorder), &title, scale, None, settings)?;
        }
        None => {
            let saves = SaveFile::at(project.save_file(target));
            run_window(machine, &title, scale, Some(saves), settings)?;
        }
    }
    Ok(())
}

fn emit(project: &Project, args: &Args) -> Outcome {
    if args.mir {
        let target = args.target(&project.manifest.targets)?;
        let program = project.check(target, &Unsaved::new());
        println!("{}", program.map_err(listed)?);
    } else {
        println!("{}", game(project, args)?.1.listing);
    }
    Ok(())
}
