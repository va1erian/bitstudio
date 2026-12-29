//! 3D projects, which have machines and words of their own.

use crate::common::{Driver, Fixture, drive, save};
use crate::sound::{SOUND, plays_beyond, show};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_sound::SoundMsg;
use rivet_project::Target;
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

/// A game with a fifth lamp, and with somebody who does not know how to run.
const LACKING: &str = "let CAT = figure(\"cat.figure\"); let DOG = figure(\"dog.figure\");
on start {
    camera.at = vec(0.0, 1.0, -4.0);
    spawn(Pos { }, Figure { figure: CAT, plays: movement(\"run\") });
    spawn(Pos { at: vec(2.0, 0.0, 0.0) }, Figure { figure: DOG, plays: movement(\"run\") });
}
system shine {
    for n in 0..5 { space.lamp(vec(n as fix, 1.0, -1.0), 6.0, color(90, 60, 30)); }
}
";

#[test]
fn what_a_game_does_without_is_told_beside_it() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let fixture = Fixture::new("space-lacks");
        let root = project(&fixture);
        let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
        write(
            "one.mesh",
            "point a -1 0 0\npoint b 0 2 0\npoint c 1 0 0\nface a b c #ffffff\n",
        );
        write("cat.figure", "part a one.mesh 0 0 0\nmove sit\npose 1\n");
        write("dog.figure", "part a one.mesh 0 0 0\nmove run\npose 1\n");
        write("src/main.rv", LACKING);
        let (image, state) = drive(theme, fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::Run));
            d.until("frames", |s| s.frames.is_some_and(|f| f > 10));
        });
        let said = "`CAT` has no movement `run`, so it does its first one, `sit`";
        assert!(
            state.problems.len() == 1 && state.problems[0].contains(said),
            "{:?}",
            state.problems
        );
        save(&image, &format!("space-lacks-{name}"));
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

/// A song with all the tracks of a 3D project, one of them in a layer of its own.
fn song() -> String {
    let notes = [
        "C3 -", "G3 -", "C4 .", "E4 .", "G4 .", ". B4", "kick .", ". hat",
    ];
    let track = |(at, notes): (usize, &str)| {
        let layer = if at == 5 { "layer: 1, " } else { "" };
        format!("    track {{ {layer}notes: \"{notes} | {notes}\" }}\n")
    };
    let tracks: String = notes.into_iter().enumerate().map(track).collect();
    format!("music THEME {{\n    speed: 20,\n{tracks}}}\n")
}

#[test]
fn a_song_is_shown_and_heard_on_its_machines() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let fixture = Fixture::new("space-sound");
        let root = project(&fixture);
        std::fs::write(root.join(SOUND), song()).unwrap();
        let (image, state) = drive(theme, fixture.config(Some(&root)), |d: &Driver| {
            show(d, SOUND);
            d.send(Msg::Do(Cmd::Listen));
            d.send(Msg::Sound(SoundMsg::Hear(Target::Ps1)));
            plays_beyond(d, 60);
        });
        assert_eq!(state.problems, [""; 0]);
        assert_eq!(state.playing.map(|p| p.0).as_deref(), Some("THEME"));
        save(&image, &format!("space-sound-{name}"));
    }
}

/// The machines beside the Play button are those of the project, also after it became
/// another.
#[test]
fn the_sounds_follow_the_manifest() {
    let fixture = Fixture::new("space-sound-manifest");
    let root = project(&fixture);
    std::fs::write(root.join(SOUND), "sound S { notes: \"C4\" }").unwrap();
    let (image, _) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        show(d, SOUND);
        d.open("rivet.toml");
        d.send(Msg::Do(Cmd::SelectAll));
        d.type_text("title = \"Flat\"\n");
        d.send(Msg::Do(Cmd::Save));
        d.checked();
        d.open(SOUND);
        d.checked();
    });
    save(&image, "space-sound-flat");
}
