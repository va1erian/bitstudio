//! The programs in `docs/guide` and `docs/cookbook`, built in a new project and
//! played: what the documents show has to work as it is printed. Code is in
//! `rust` blocks, a page's sound file in `snd` blocks.

mod guide {
    mod recipes;
}

use rivet_machine::script::Script;
use rivet_machine::{Machine, picture_png};
use rivet_pc::debug::TestOptions;
use rivet_project::{Game, MANIFEST, Project, TEMPLATES, Target, Template, Unsaved, run_tests};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

fn docs(folder: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(folder)
}

/// The Rivet code of a page, block by block.
fn blocks(page: &Path) -> Vec<String> {
    blocks_of(page, "rust")
}

/// The code of a page that is in one `language`, block by block.
fn blocks_of(page: &Path, language: &str) -> Vec<String> {
    let text = std::fs::read_to_string(page).expect("the page");
    let text = text.replace("\r\n", "\n");
    let fence = format!("```{language}\n");
    let parts = text.split(&fence).skip(1);
    parts
        .map(|part| part.split("```").next().unwrap_or_default().to_owned())
        .collect()
}

/// The sound file that a page gives.
fn sounds_of(folder: &str, name: &str) -> String {
    blocks_of(&docs(folder).join(format!("{name}.md")), "snd").concat()
}

/// The pages of a folder with code in them, by name.
fn pages(folder: &str) -> Vec<(String, Vec<String>)> {
    let files = std::fs::read_dir(docs(folder)).expect("the folder");
    let pages = files.map(|file| {
        let path = file.expect("a file").path();
        let name = path.file_stem().expect("a name").to_string_lossy();
        (name.into_owned(), blocks(&path))
    });
    pages.filter(|(_, blocks)| !blocks.is_empty()).collect()
}

/// A program: its code and its sound file.
struct Program {
    code: String,
    sounds: String,
}

/// The program at the end of a recipe, with the recipe's sounds.
fn recipe(name: &str) -> Program {
    let found = blocks(&docs("cookbook").join(format!("{name}.md")));
    Program {
        code: found.last().expect("a program").clone(),
        sounds: sounds_of("cookbook", name),
    }
}

/// The page that is about a 3D project.
const IN_SPACE: &str = "first-3d-game";

/// The starter project, whose pictures all of the programs use but those in 3D.
struct Starter {
    folder: PathBuf,
    project: Project,
}

impl Starter {
    fn new() -> Starter {
        Starter::of(&TEMPLATES[0])
    }

    fn of(template: &Template) -> Starter {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let id = (std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let folder = std::env::temp_dir().join(format!("rivet-guide-{}-{}", id.0, id.1));
        let _ = std::fs::remove_dir_all(&folder);
        let project = template.create(&folder, "A game").expect("created");
        Starter { folder, project }
    }

    /// The same, with more lines in its manifest.
    fn with(settings: &str) -> Starter {
        let mut starter = Starter::new();
        let file = starter.folder.join(MANIFEST);
        let mut text = std::fs::read_to_string(&file).expect("a manifest");
        text.push_str(settings);
        std::fs::write(&file, text).expect("it is written");
        starter.project = Project::open(&starter.folder).expect("it opens");
        starter
    }

    /// Starts `source` with `probe` behind it, so that its systems run last.
    fn machine(&self, source: &Program, probe: &str, target: Target) -> Box<dyn Machine> {
        let text = format!("{}\n{probe}", source.code);
        // The starter's own sounds are never part of a page's program.
        let unsaved = Unsaved::from([
            ("src/main.rv".into(), text.into()),
            ("src/sound.snd".into(), source.sounds.clone().into()),
        ]);
        let program = self
            .project
            .check(target, &unsaved)
            .unwrap_or_else(|problems| {
                let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
                panic!("{}:\n{}", target.title(), lines.join("\n"))
            });
        let game = Game::build(&program).expect("it fits");
        game.machine().expect("it loads")
    }
}

impl Drop for Starter {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn play(machine: &mut dyn Machine, frames: u32, script: &str) -> Vec<i32> {
    let script = Script::parse(script).expect("a script");
    let mut log = Vec::new();
    for frame in 0..frames {
        machine.step(script.pads(frame)).expect("it runs");
        log.extend(machine.take_log());
    }
    log.iter().map(|n| n.parse().expect("a number")).collect()
}

/// Plays `source` everywhere, and saves the last picture of each machine as
/// `target/snapshots/guide-NAME-MACHINE.png`. They must show something.
fn play_everywhere(starter: &Starter, name: &str, source: &Program, frames: u32, script: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/snapshots");
    std::fs::create_dir_all(&folder).expect("the folder");
    for &target in starter.project.manifest.targets.list() {
        let mut machine = starter.machine(source, "", target);
        play(machine.as_mut(), frames, script);
        let picture = machine.picture();
        let varied = picture.chunks(4).any(|pixel| pixel != &picture[..4]);
        assert!(varied, "{name} shows nothing on {}", target.title());
        let machine_name = target.title().to_lowercase().replace(' ', "-");
        let file = folder.join(format!("guide-{name}-{machine_name}.png"));
        let png = picture_png(machine.as_ref()).expect("a picture");
        std::fs::write(file, png).expect("it is written");
    }
}

#[test]
fn the_code_on_a_page_of_the_guide_is_one_program() {
    for (name, blocks) in pages("guide") {
        println!("{name}");
        // What the page says to put into `rivet.toml` is part of the program.
        let page = docs("guide").join(format!("{name}.md"));
        let starter = if name == IN_SPACE {
            Starter::of(Template::find("walk").expect("it exists"))
        } else {
            Starter::with(&blocks_of(&page, "toml").concat())
        };
        // So is what it puts in the level, piece by piece.
        let level = blocks_of(&page, "level").concat();
        if !level.is_empty() {
            let file = starter.folder.join("levels/yard.level");
            std::fs::write(file, level).expect("it is written");
        }
        let program = Program {
            code: blocks.concat(),
            sounds: sounds_of("guide", &name),
        };
        play_everywhere(&starter, &name, &program, 120, "");
    }
}

#[test]
fn the_code_about_keywords_is_one_program() {
    let page = docs("keywords.md");
    let program = Program {
        code: blocks(&page).concat(),
        sounds: blocks_of(&page, "snd").concat(),
    };
    play_everywhere(&Starter::new(), "keywords", &program, 60, "");
}

/// The pages that show tests, with the page whose code is the game that they are for.
#[test]
fn the_tests_on_the_pages_pass() {
    for name in ["guide/testing", "keywords", "language"] {
        let page = docs("").join(format!("{name}.md"));
        let tests = blocks_of(&page, "rust test").concat();
        assert!(!tests.is_empty(), "{name} shows no test");
        let starter = Starter::new();
        let write = |file: &str, text: String| {
            let file = starter.folder.join(file);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("made");
            std::fs::write(file, text).expect("written");
        };
        // The code of the reference is many programs, and its tests need none of it.
        if name != "language" {
            write("src/main.rv", blocks(&page).concat());
            write("src/sound.snd", blocks_of(&page, "snd").concat());
        }
        write("tests/main.rv", tests);
        let image = starter.project.build_tests();
        let image = image.unwrap_or_else(|problems| panic!("{name}: {problems:#?}"));
        for report in run_tests(&image, None, &TestOptions::default()) {
            assert!(report.failure.is_none(), "{name}: {report}");
        }
    }
}

/// Lines without what surrounds them, to find an excerpt in a program.
fn lines(code: &str) -> Vec<&str> {
    let lines = code.lines().map(str::trim);
    lines.filter(|line| !line.is_empty()).collect()
}

#[test]
fn the_excerpts_of_a_recipe_are_from_its_program() {
    for (name, blocks) in pages("cookbook") {
        let (program, excerpts) = blocks.split_last().expect("a program");
        let program = lines(program);
        for part in excerpts.iter().flat_map(|excerpt| excerpt.split("\n\n")) {
            let part = lines(part);
            let mut places = program.windows(part.len());
            assert!(places.any(|place| place == part), "{name}: {part:#?}");
        }
    }
}
