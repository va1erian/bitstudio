//! Creating projects and files, settings, builds and the running game.

use crate::common::{Driver, Fixture, drive};
use bitstudio::ui::{Cmd, Msg};
use xui::Theme;
use xui::message::Key;

fn row(d: &Driver, name: &str) -> usize {
    let files = d.state().files;
    files.iter().position(|f| f == name).unwrap()
}

#[test]
fn a_new_project_is_created_and_opened() {
    let fixture = Fixture::new("new-project");
    let folder = fixture.folder.path().join("fresh");
    let typed = folder.display().to_string();
    let mut store = fixture.store();
    let (_, state) = drive(Theme::light(), fixture.config(None), move |d: &Driver| {
        d.send(Msg::Do(Cmd::NewProject));
        d.send(Msg::FieldText(0, typed));
        d.send(Msg::FieldText(1, "Fresh".to_owned()));
        d.send(Msg::FieldChoice(2, 1));
        d.send(Msg::FormButton(0));
        d.checked();
    });
    assert_eq!(state.project.as_deref(), Some("Fresh"));
    assert_eq!(state.current.as_deref(), Some("src/main.rv"));
    assert!(state.problems.is_empty(), "{:?}", state.problems);
    assert_eq!(store.load().0.recent.len(), 1);
}

#[test]
fn files_are_created_renamed_and_deleted_from_the_explorer() {
    let fixture = Fixture::new("explorer");
    let root = fixture.starter();
    let folder = root.clone();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::NewFile));
            d.send(Msg::FieldText(0, "src/more.rv".to_owned()));
            d.send(Msg::FormButton(0));
            assert_eq!(d.state().current.as_deref(), Some("src/more.rv"));

            d.send(Msg::Do(Cmd::NewFile));
            d.send(Msg::FieldText(0, "../out.rv".to_owned()));
            d.send(Msg::FormButton(0));
            assert_eq!(d.state().form.as_deref(), Some("New file"), "refused");
            d.key(Key::ESCAPE, true);

            d.send(Msg::TreeSelect(row(d, "src/more.rv")));
            d.send(Msg::Do(Cmd::Rename));
            d.send(Msg::FieldText(0, "src/other.rv".to_owned()));
            d.send(Msg::FormButton(0));
            assert_eq!(d.state().current.as_deref(), Some("src/other.rv"));
            assert!(folder.join("src/other.rv").is_file());

            d.send(Msg::Do(Cmd::Delete));
            assert!(
                folder.join("src/other.rv").is_file(),
                "not before confirming"
            );
            d.send(Msg::FormButton(0));
            assert!(!folder.join("src/other.rv").exists());
            assert_eq!(d.state().current.as_deref(), Some("src/main.rv"));

            d.send(Msg::Do(Cmd::NewPicture));
            d.send(Msg::FormButton(0));
            assert!(folder.join("gfx/picture.png").is_file());
            assert_eq!(d.state().form, None, "the picture opens in its editor");

            d.send(Msg::TreeSelect(row(d, "gfx")));
            d.send(Msg::Do(Cmd::NewMap));
            d.send(Msg::FieldChoice(3, 1));
            d.send(Msg::FormButton(0));
            let map = std::fs::read_to_string(folder.join("gfx/level.map")).unwrap();
            assert!(map.contains("# tiles gfx/"), "{map}");
        },
    );
}

#[test]
fn settings_are_written_to_the_manifest() {
    let fixture = Fixture::new("manifest");
    let root = fixture.starter();
    let manifest = root.join("rivet.toml");
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.send(Msg::Do(Cmd::ProjectSettings));
        d.send(Msg::FieldText(2, "0".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form.as_deref(), Some("Project settings"));
        d.send(Msg::FieldText(1, "Someone".to_owned()));
        d.send(Msg::FieldText(2, "64".to_owned()));
        d.send(Msg::FormButton(0));
    });
    assert_eq!(state.form, None);
    let text = std::fs::read_to_string(manifest).unwrap();
    assert!(
        text.contains("Someone") && text.contains("entities = 64"),
        "{text}"
    );
}

#[test]
fn every_machine_builds_and_the_log_of_the_console_is_clear() {
    let fixture = Fixture::new("build-all");
    let root = fixture.starter();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::BuildAll));
        d.until("the build", |s| !s.building);
    });
    for target in ["PC: ", "Mega Drive: ", "Super Nintendo: "] {
        assert!(
            state.console.iter().any(|l| l.starts_with(target)),
            "{:?}",
            state.console
        );
    }
}

#[test]
fn exporting_without_its_player_says_how_to_build_it() {
    let fixture = Fixture::new("no-player");
    let root = fixture.starter();
    let mut config = fixture.config(Some(&root));
    config.players = Some(fixture.folder.path().to_owned());
    drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        for command in [Cmd::Export, Cmd::ExportWeb] {
            d.send(Msg::Do(command));
            assert_eq!(d.state().form.as_deref(), Some("Cannot export"));
            assert!(!d.state().building);
        }
    });
}

#[test]
fn a_web_page_is_exported_from_the_window() {
    let fixture = Fixture::new("web-page");
    let root = fixture.starter();
    let players = fixture.folder.path().to_owned();
    let page = include_str!("../../../rivet-web/page/index.html");
    std::fs::write(players.join(rivet_project::WEB_PLAYER), page).unwrap();
    let mut config = fixture.config(Some(&root));
    config.players = Some(players);
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::ExportWeb));
        d.until("the export", |s| !s.building);
    });
    assert!(
        state.console.iter().any(|l| l.starts_with("Web page: ")),
        "{:?}",
        state.console
    );
}

#[test]
fn choices_made_with_the_arrow_keys_count() {
    let fixture = Fixture::new("arrows");
    let root = fixture.starter();
    let folder = root.clone();
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, move |d: &Driver| {
        d.checked();
        let pick = |x, y| {
            d.stage.click(x, y);
            d.key(Key::DOWN, true);
            d.key(Key::RETURN, true);
        };
        // The chooser at the right end of the toolbar.
        pick(1360, 49);
        d.send(Msg::Do(Cmd::Build));
        d.until("the build", |s| !s.building);

        d.send(Msg::Do(Cmd::NewMap));
        pick(720, 590);
        d.send(Msg::FormButton(0));
        let map = std::fs::read_to_string(folder.join("maps/level.map")).unwrap();
        assert!(map.contains("# tiles gfx/"), "{map}");
    });
    let built = |name: &str| state.console.iter().any(|l| l.starts_with(name));
    assert!(
        built("Mega Drive: ") && !built("PC: "),
        "{:?}",
        state.console
    );
}

#[test]
fn keys_reach_the_game_and_its_log_reaches_the_console() {
    let fixture = Fixture::new("pads");
    let root = fixture.starter();
    let source =
        "system s {\n    if pad.pressed.left { log(41); }\n    if pad.pressed.a { log(42); }\n}\n";
    std::fs::write(root.join("src/main.rv"), source).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.send(Msg::Do(Cmd::Run));
        d.until("frames", |s| s.frames.is_some_and(|f| f > 2));
        d.send(Msg::FocusGame);
        d.key(Key::LEFT, true);
        d.until("left", |s| s.console.iter().any(|l| l == "41"));
        d.key(Key::LEFT, false);
        d.key(Key::Z, true);
        d.until("a", |s| s.console.iter().any(|l| l == "42"));
        d.shortcut(Key::F5, false, true);
        assert_eq!(d.state().frames, None, "stopped");
    });
    assert_eq!(state.frames, None);
}

#[test]
fn a_runtime_error_is_reported_with_its_line() {
    let fixture = Fixture::new("runtime");
    let root = fixture.starter();
    let source =
        "resource a: [u8; 2] = [0; 2];\nresource i: u16 = 7;\nsystem s {\n    a[i] = 1;\n}\n";
    std::fs::write(root.join("src/main.rv"), source).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.send(Msg::Do(Cmd::Run));
        d.until("the error", |s| {
            s.console.iter().any(|l| l.starts_with("src/main.rv:4: "))
        });
        let at = d.state().console.len() - 1;
        d.send(Msg::ConsoleLine(at));
    });
    assert_eq!(state.current.as_deref(), Some("src/main.rv"));
}
