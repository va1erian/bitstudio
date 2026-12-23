//! Pictures of the window in both themes, in `target/snapshots`.

mod common;

use common::{Driver, Fixture, drive, save};
use mdstudio::ui::{Cmd, Msg};
use xui::Theme;
use xui::message::Key;

type Themed = (&'static str, fn() -> Theme);
const THEMES: [Themed; 2] = [("light", Theme::light), ("dark", Theme::dark)];

#[test]
fn start_page() {
    for (name, theme) in THEMES {
        let fixture = Fixture::new("shot-start");
        let mut settings = fixture.store().load().0;
        settings.remember(std::path::Path::new("C:/games/star-catcher"));
        settings.remember(std::path::Path::new("C:/games/bricks"));
        fixture.store().save(&settings).unwrap();
        let (image, state) = drive(theme(), fixture.config(None), |_| {});
        assert_eq!(state.project, None);
        save(&image, &format!("start-{name}"));
    }
}

#[test]
fn code_with_a_problem() {
    for (name, theme) in THEMES {
        let fixture = Fixture::new("shot-code");
        let root = fixture.starter();
        let main = root.join("src/main.rv");
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::write(&main, text.replace("score += 10;", "scroe += 10;")).unwrap();
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Problem(0));
        });
        assert!(
            state.problems[0].starts_with("src/main.rv:"),
            "{:?}",
            state.problems
        );
        save(&image, &format!("code-{name}"));
    }
}

#[test]
fn running_game() {
    for (name, theme) in THEMES {
        let fixture = Fixture::new("shot-game");
        let root = fixture.starter();
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::Run));
            d.until("frames", |s| s.frames.is_some_and(|f| f > 45));
            d.send(Msg::FocusGame);
            d.key(Key::LEFT, true);
            d.until("more frames", |s| s.frames.is_some_and(|f| f > 90));
            d.send(Msg::Do(Cmd::Pause));
            d.send(Msg::Do(Cmd::Step));
            d.until("the last frame", |_| true);
        });
        assert!(
            state.console.iter().any(|l| l.starts_with("PC: ")),
            "{:?}",
            state.console
        );
        save(&image, &format!("game-{name}"));
    }
}

#[test]
fn dialogs() {
    for (name, theme) in THEMES {
        let fixture = Fixture::new("shot-settings");
        let root = fixture.starter();
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::ProjectSettings));
        });
        assert_eq!(state.form.as_deref(), Some("Project settings"));
        save(&image, &format!("settings-{name}"));
        let fixture = Fixture::new("shot-new");
        let (image, _) = drive(theme(), fixture.config(None), |d: &Driver| {
            d.send(Msg::Do(Cmd::NewProject));
        });
        save(&image, &format!("new-project-{name}"));
    }
}
