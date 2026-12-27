//! Building the project for one machine or all of them.

use super::guarded;
use rivet_pc::debug::DebugImage;
use rivet_project::{Game, Problem, Project, Target, export_page, export_player};
use std::path::{Path, PathBuf};

/// A form to hand the PC game out in, with the player it is made of.
#[derive(Clone, Debug)]
pub enum Export {
    /// A program for this computer's system.
    Program(PathBuf),
    /// A web page.
    Page(PathBuf),
}

/// What to build.
#[derive(Clone, Debug)]
pub struct BuildRequest {
    /// The project's folder.
    pub root: PathBuf,
    /// The machines.
    pub targets: Vec<Target>,
    /// What to make of the PC build, if anything.
    pub export: Option<Export>,
}

/// How a build went.
#[derive(Clone, Debug, Default)]
pub struct BuildOutcome {
    /// The folder that was built.
    pub root: PathBuf,
    /// Lines for the console.
    pub lines: Vec<String>,
    /// Why it failed.
    pub problems: Vec<Problem>,
    /// The games that were built, with where they were written.
    pub games: Vec<(Game, PathBuf)>,
    /// The PC game built for the debugger, which is nowhere on disk.
    pub debug: Option<DebugImage>,
}

/// Builds what is on disk, stopping at the first machine that fails.
pub fn run(request: &BuildRequest) -> BuildOutcome {
    let mut outcome = BuildOutcome {
        root: request.root.clone(),
        ..BuildOutcome::default()
    };
    for &target in &request.targets {
        if let Err(problems) = guarded(|| one(request, target, &mut outcome)) {
            outcome.fail(target, problems);
            break;
        }
    }
    outcome
}

/// Builds what is on disk in the folder `root` for the PC's debugger, writing
/// nothing. A request of its own, as there is nothing to export and no other
/// machine to debug.
pub fn run_debug(root: &Path) -> BuildOutcome {
    let mut outcome = BuildOutcome {
        root: root.to_owned(),
        ..BuildOutcome::default()
    };
    let built = guarded(|| Project::open(root).map_err(|p| vec![p])?.build_debug());
    match built {
        Ok(image) => {
            let line = format!("{}: built for debugging", Target::Pc.title());
            outcome.lines.push(line);
            outcome.debug = Some(image);
        }
        Err(problems) => outcome.fail(Target::Pc, problems),
    }
    outcome
}

impl BuildOutcome {
    fn fail(&mut self, target: Target, problems: Vec<Problem>) {
        self.lines.push(format!("{}: build failed", target.title()));
        self.lines.extend(problems.iter().map(ToString::to_string));
        self.problems = problems;
    }
}

fn one(
    request: &BuildRequest,
    target: Target,
    outcome: &mut BuildOutcome,
) -> Result<(), Vec<Problem>> {
    let failed = |message: String| vec![Problem::general(message)];
    let project = Project::open(&request.root).map_err(|p| vec![p])?;
    let game = project.build(target)?;
    let path = project.output(target);
    game.save(&path)
        .map_err(|e| failed(format!("cannot write {}: {e}", path.display())))?;
    outcome.lines.push(format!(
        "{}: {} ({} bytes)",
        target.title(),
        path.display(),
        game.bytes.len()
    ));
    let sizes = game
        .footprint
        .iter()
        .map(|f| format!("    {}", f.summary()));
    outcome.lines.extend(sizes);
    if let Some(export) = &request.export
        && !target.is_console()
    {
        let line = exported(export, &path, &project.manifest.title).map_err(failed)?;
        outcome.lines.push(line);
    }
    outcome.games.push((game, path));
    Ok(())
}

/// Exports the PC game saved at `game` and returns the console's line about it.
fn exported(export: &Export, game: &Path, title: &str) -> Result<String, String> {
    let (what, player, made) = match export {
        Export::Program(player) => ("PC program", player, export_player(player, game)),
        Export::Page(player) => ("Web page", player, export_page(player, game, title)),
    };
    let path = made.map_err(|e| format!("cannot export with {}: {e}", player.display()))?;
    Ok(format!("{what}: {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use rivet_project::TEMPLATES;

    #[test]
    fn builds_are_written_and_a_missing_player_is_reported() {
        let folder = TempFolder::new("build");
        TEMPLATES[1].create(folder.path(), "T").unwrap();
        let mut request = BuildRequest {
            root: folder.path().to_owned(),
            targets: Target::FLAT.to_vec(),
            export: None,
        };
        let outcome = run(&request);
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert_eq!(outcome.games.len(), 3);
        assert!(outcome.games.iter().all(|(_, path)| path.is_file()));
        request.export = Some(Export::Program(folder.path().join("no-player")));
        let outcome = run(&request);
        assert!(outcome.problems[0].message.contains("cannot export"));
    }

    #[test]
    fn a_debug_build_writes_nothing() {
        let folder = TempFolder::new("debug-build");
        TEMPLATES[1].create(folder.path(), "T").unwrap();
        let outcome = run_debug(folder.path());
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert!(outcome.debug.is_some() && outcome.games.is_empty());
        assert_eq!(outcome.lines, ["PC: built for debugging"]);
        assert!(!folder.path().join("build").exists());
        std::fs::write(folder.path().join("src/main.rv"), "on start {").unwrap();
        let outcome = run_debug(folder.path());
        assert!(outcome.debug.is_none() && !outcome.problems.is_empty());
        assert_eq!(outcome.lines[0], "PC: build failed");
    }

    #[test]
    fn export_makes_a_program_next_to_the_game() {
        let folder = TempFolder::new("export");
        TEMPLATES[1].create(folder.path(), "T").unwrap();
        let player = folder.path().join("player.bin");
        std::fs::write(&player, b"player").unwrap();
        let outcome = run(&BuildRequest {
            root: folder.path().to_owned(),
            targets: vec![Target::Pc],
            export: Some(Export::Program(player)),
        });
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert!(outcome.lines.iter().any(|l| l.starts_with("PC program: ")));
    }

    #[test]
    fn export_makes_a_web_page_next_to_the_game() {
        let folder = TempFolder::new("export-page");
        TEMPLATES[1].create(folder.path(), "Cats & Dogs").unwrap();
        let player = folder.path().join("player.html");
        std::fs::write(&player, include_str!("../../../rivet-web/page/index.html")).unwrap();
        let outcome = run(&BuildRequest {
            root: folder.path().to_owned(),
            targets: vec![Target::Pc],
            export: Some(Export::Page(player)),
        });
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        let page = outcome.games[0].1.with_extension("html");
        let line = format!("Web page: {}", page.display());
        assert!(outcome.lines.contains(&line), "{:?}", outcome.lines);
        let page = std::fs::read_to_string(page).unwrap();
        assert!(page.contains("<title>Cats &amp; Dogs</title>"), "{page}");
    }

    #[test]
    fn a_page_that_is_not_the_player_page_is_reported() {
        let folder = TempFolder::new("export-bad-page");
        TEMPLATES[1].create(folder.path(), "T").unwrap();
        let player = folder.path().join("player.html");
        std::fs::write(&player, "<html>").unwrap();
        let outcome = run(&BuildRequest {
            root: folder.path().to_owned(),
            targets: vec![Target::Pc],
            export: Some(Export::Page(player)),
        });
        assert!(outcome.problems[0].message.contains("cannot export"));
    }
}
