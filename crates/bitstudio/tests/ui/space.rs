//! 3D projects, which have machines and words of their own.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use std::path::PathBuf;
use xui::Theme;

const PROGRAM: &str = "let mut taps: i32 = 0;

on start { log(7); }

system show {
    if pad.pressed.a { taps += 1; }
    screen.text(116, 100, \"HELLO, 3D!\");
    screen.number(116, 116, taps, 4);
}
";

/// A 3D project; there is no template for one yet.
fn project(fixture: &Fixture) -> PathBuf {
    let root = fixture.folder.path().join("space");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("rivet.toml"),
        "title = \"Space\"\nkind = \"3d\"\n",
    )
    .unwrap();
    std::fs::write(root.join("src/main.rv"), PROGRAM).unwrap();
    root
}

/// Whether the console has a line that begins like this.
fn told(lines: &[String], start: &str) -> bool {
    lines.iter().any(|line| line.starts_with(start))
}

#[test]
fn a_game_runs_on_the_playstation() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let fixture = Fixture::new("space-run");
        let root = project(&fixture);
        let (image, state) = drive(theme, fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::TargetPs1));
            d.checked();
            d.send(Msg::Do(Cmd::Run));
            d.until("frames", |s| s.frames.is_some_and(|f| f > 30));
        });
        assert_eq!(state.problems, [""; 0]);
        assert!(told(&state.console, "PlayStation: "), "{:?}", state.console);
        let size = state.memory.first().map(|row| row[0].as_str());
        assert!(size.is_some_and(|s| s.starts_with("PlayStation (program of ")));
        save(&image, &format!("space-{name}"));
    }
}

#[test]
fn all_its_machines_are_built_and_no_other() {
    let fixture = Fixture::new("space-all");
    let root = project(&fixture);
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        // It has none, so this does nothing.
        d.send(Msg::Do(Cmd::TargetSnes));
        d.send(Msg::Do(Cmd::BuildAll));
        d.until("the build", |s| !s.building);
    });
    let built = |name: &str| told(&state.console, &format!("{name}: "));
    assert!(built("PC") && built("PlayStation"), "{:?}", state.console);
    assert!(!built("Super Nintendo") && !built("Mega Drive"));
}

#[test]
fn the_machines_follow_the_manifest_and_the_project() {
    let fixture = Fixture::new("space-manifest");
    let (root, flat) = (project(&fixture), fixture.starter());
    let mut store = fixture.store();
    let mut settings = store.load().0;
    settings.target = "snes".into();
    store.save(&settings).unwrap();
    fn build(d: &Driver) -> Vec<String> {
        d.send(Msg::Do(Cmd::Build));
        d.until("the build", |s| !s.building);
        d.state().console
    }
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        assert!(told(&build(d), "PC: "), "the first one it has");
        d.send(Msg::Do(Cmd::CloseProject));
        d.send(Msg::OpenRecent(0));
        d.checked();
        assert!(told(&build(d), "PC: "));
    });
    drive(Theme::light(), fixture.config(Some(&flat)), |d: &Driver| {
        d.checked();
        assert!(told(&build(d), "Super Nintendo: "), "the choice is kept");
    });
}
