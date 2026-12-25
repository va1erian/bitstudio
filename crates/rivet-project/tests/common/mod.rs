//! Building small programs for the tests that compare machines.

use rivet_machine::Machine;
use rivet_project::{Game, MANIFEST, Manifest, Project, Target, Unsaved};

/// Builds `source` as the program of the project in `tests/data`, with
/// `files` in place of the ones on disk, the manifest among them. Sounds go in
/// `src/sound.snd`.
pub fn machine(source: &str, files: &Unsaved, target: Target) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut project = Project::open(root).expect("a manifest");
    if let Some(text) = files.get(MANIFEST) {
        let text = String::from_utf8_lossy(text);
        project.manifest = Manifest::parse(&text).expect("a manifest");
    }
    let mut unsaved = files.clone();
    unsaved.insert("src/main.rv".into(), source.into());
    let program = project.check(target, &unsaved).unwrap_or_else(|problems| {
        let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!("{}", lines.join("\n"))
    });
    let game = Game::build(&program).expect("it fits");
    game.machine().expect("it loads")
}
