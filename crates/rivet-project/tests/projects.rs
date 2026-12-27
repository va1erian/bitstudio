//! Projects on disk, from template to running game.

use rivet_machine::Pad;
use rivet_project::{Game, Project, TEMPLATES, Target, Template, Unsaved};
use std::path::PathBuf;

/// A folder that is removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("rivet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn templates_run_on_every_machine() {
    for template in TEMPLATES {
        let folder = Folder::new(template.id);
        let project = template.create(&folder.0, "A game").expect("created");
        for &target in template.kind.targets() {
            let game = project.build(target).expect("it builds");
            let mut machine = game.machine().expect("it loads");
            let mut sound = Vec::new();
            for _ in 0..120 {
                machine.step([Pad(0); 2]).expect("it runs");
                machine.take_audio(&mut sound);
            }
            // Only the starter has a tune.
            let heard = sound.windows(2).any(|w| (w[1][0] - w[0][0]).abs() > 0.004);
            assert_eq!(heard, template.id == "starter", "{}", target.title());
            let first = &machine.picture()[..4];
            let varied = machine.picture().chunks(4).any(|pixel| pixel != first);
            assert!(
                varied,
                "{} shows nothing on {}",
                template.id,
                target.title()
            );
        }
    }
}

#[test]
fn a_folder_with_files_is_left_alone() {
    let folder = Folder::new("full");
    std::fs::create_dir_all(&folder.0).expect("created");
    std::fs::write(folder.0.join("notes.txt"), "mine").expect("written");
    assert!(TEMPLATES[0].create(&folder.0, "A game").is_err());
    assert_eq!(std::fs::read_dir(&folder.0).expect("readable").count(), 1);
}

#[test]
fn problems_point_into_unsaved_text() {
    let folder = Folder::new("unsaved");
    let empty = Template::find("empty").expect("it exists");
    let project = empty.create(&folder.0, "A game").expect("created");
    let text = "on start {\n    é = 1;\n}\n";
    let unsaved = Unsaved::from([("src/main.rv".into(), text.into())]);
    let problems = project.check(Target::Pc, &unsaved).expect_err("a mistake");
    let place = problems[0].place.as_ref().expect("a place");
    assert_eq!(
        (place.file.as_str(), place.line, place.column),
        ("src/main.rv", 2, 5)
    );
    project
        .check(Target::Pc, &Unsaved::new())
        .expect("the file is fine");
}

#[test]
fn a_sheet_that_nothing_set_is_one_blank_tile() {
    let folder = Folder::new("no-sheet");
    let empty = Template::find("empty").expect("it exists");
    let project = empty.create(&folder.0, "A game").expect("created");
    // No picture is a painting, so there are no other tiles to look up.
    let text = "struct A { sheet: tiles }
        on start { let e = spawn(A); front.put(0, 0, e[A].sheet.at(0)); }";
    let unsaved = Unsaved::from([("src/main.rv".into(), text.into())]);
    for target in Target::FLAT {
        let program = project.check(target, &unsaved).expect("it compiles");
        let game = Game::build(&program).expect("it fits");
        let mut machine = game.machine().expect("it loads");
        for _ in 0..10 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
    }
}

#[test]
fn problems_of_the_settings_name_the_manifest() {
    let folder = Folder::new("settings");
    let empty = Template::find("empty").expect("it exists");
    let mut project = empty.create(&folder.0, "A game").expect("created");
    project.manifest.font.file = Some("gfx/none.png".into());
    // Another name for the manifest shows that it is replaced, not written into.
    let kept = folder.0.join("kept.toml");
    std::fs::hard_link(folder.0.join("rivet.toml"), &kept).expect("linked");
    let old = std::fs::read(&kept).expect("read");
    project.save_manifest().expect("saved");
    assert_eq!(std::fs::read(&kept).expect("read"), old);
    let project = Project::open(&folder.0).expect("it opens");
    let problems = project.check(Target::Pc, &Unsaved::new());
    let problem = problems.expect_err("no font").remove(0);
    assert_eq!(problem.place, None);
    let found = problem.to_string();
    let wanted = "rivet.toml: `[font]`: cannot read `gfx/none.png`";
    assert!(found.starts_with(wanted), "{found}");
}

#[test]
fn assets_stay_inside_the_project() {
    let folder = Folder::new("inside");
    let empty = Template::find("empty").expect("it exists");
    let project = empty.create(&folder.0, "A game").expect("created");
    for path in ["../a.png", "/a.png", "C:/a.png", "gfx\\\\a.png"] {
        let text = format!("let T = tiles(\"{path}\"); on start {{ back.put(0, 0, T); }}");
        let unsaved = Unsaved::from([("src/main.rv".into(), text.into_bytes())]);
        let problems = project.check(Target::Pc, &unsaved).expect_err(path);
        assert!(
            problems[0].to_string().contains("project"),
            "{path}: {}",
            problems[0]
        );
    }
}

#[test]
fn projects_open_by_folder_and_manifest() {
    let folder = Folder::new("open");
    TEMPLATES[1]
        .create(&folder.0, "Two Words")
        .expect("created");
    let project = Project::open(folder.0.join("rivet.toml")).expect("it opens");
    assert_eq!(project.root(), folder.0);
    assert!(
        project
            .output(Target::Snes)
            .ends_with("build/snes/two-words.sfc")
    );
    assert!(Project::open(folder.0.join("nowhere")).is_err());
}
