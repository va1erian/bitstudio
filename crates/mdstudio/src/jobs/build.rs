//! Building the project for one machine or all of them.

use super::guarded;
use rivet_project::{Game, Problem, Project, Target, export_player};
use std::path::PathBuf;

/// What to build.
#[derive(Clone, Debug)]
pub struct BuildRequest {
    /// The project's folder.
    pub root: PathBuf,
    /// The machines.
    pub targets: Vec<Target>,
    /// The player program, when a PC program should be made of the PC build.
    pub player: Option<PathBuf>,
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
}

/// Builds what is on disk, stopping at the first machine that fails.
pub fn run(request: &BuildRequest) -> BuildOutcome {
    let mut outcome = BuildOutcome {
        root: request.root.clone(),
        ..BuildOutcome::default()
    };
    for &target in &request.targets {
        if let Err(problems) = guarded(|| one(request, target, &mut outcome)) {
            outcome
                .lines
                .push(format!("{}: build failed", target.title()));
            outcome
                .lines
                .extend(problems.iter().map(ToString::to_string));
            outcome.problems = problems;
            break;
        }
    }
    outcome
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
    if let Some(player) = &request.player
        && target == Target::Pc
    {
        let program = export_player(player, &path)
            .map_err(|e| failed(format!("cannot export with {}: {e}", player.display())))?;
        outcome
            .lines
            .push(format!("PC program: {}", program.display()));
    }
    outcome.games.push((game, path));
    Ok(())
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
            targets: Target::ALL.to_vec(),
            player: None,
        };
        let outcome = run(&request);
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert_eq!(outcome.games.len(), 3);
        assert!(outcome.games.iter().all(|(_, path)| path.is_file()));
        request.player = Some(folder.path().join("no-player"));
        let outcome = run(&request);
        assert!(outcome.problems[0].message.contains("cannot export"));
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
            player: Some(player),
        });
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert!(outcome.lines.iter().any(|l| l.starts_with("PC program: ")));
    }
}
