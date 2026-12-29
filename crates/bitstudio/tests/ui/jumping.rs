//! Going to where names are declared.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use std::path::PathBuf;
use xui::Theme;
use xui::message::Key;

const SOURCE: &str = "\
system tick {
    front.number(1, 1, points(), 3);
}
";

/// A project of two files, whose main one is [`SOURCE`].
fn two_files(fixture: &Fixture) -> PathBuf {
    let root = fixture.starter();
    std::fs::write(root.join("src/main.rv"), SOURCE).unwrap();
    let other = "// Points.\nfn points() -> i32 { 7 }\n";
    std::fs::write(root.join("src/points.rv"), other).unwrap();
    root
}

/// Moves the caret by the arrow keys.
fn step(d: &Driver, down: usize, right: usize) {
    d.key(Key::HOME, true);
    for _ in 0..down {
        d.key(Key::DOWN, true);
    }
    for _ in 0..right {
        d.key(Key::RIGHT, true);
    }
}

#[test]
fn a_name_leads_to_its_file_and_a_keyword_to_the_guide() {
    let fixture = Fixture::new("jump");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        // Lines typed above are not saved, and count.
        d.type_text("\n");
        step(d, 1, 25);
        d.key(Key::F12, true);
        assert_eq!(d.state().current.as_deref(), Some("src/points.rv"));
        assert_eq!(d.state().caret, Some((2, 4)));
        // `fn`, before the name.
        step(d, 0, 0);
        d.key(Key::F12, true);
        assert_eq!(d.state().guide.as_deref(), Some("Keywords"));
    });
    assert_eq!(state.current.as_deref(), Some("//Guide"));
    save(&image, "jump-keyword");
}

#[test]
fn a_built_in_name_leads_to_the_prelude_which_cannot_be_changed() {
    let fixture = Fixture::new("jump-prelude");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::dark(), config, |d: &Driver| {
        d.checked();
        step(d, 1, 12);
        d.key(Key::F12, true);
        let part = "//prelude/playfields.rv";
        assert_eq!(d.state().current.as_deref(), Some(part));
        let place = d.state().caret;
        for command in [Cmd::Cut, Cmd::Undo, Cmd::Paste, Cmd::SelectAll, Cmd::Copy] {
            d.send(Msg::Do(command));
        }
        d.type_text("x\n");
        d.key(Key::DELETE, true);
        d.shortcut(Key::S, true, false);
        assert!(d.state().tabs.iter().all(|(_, unsaved)| !unsaved));
        // The text is as it was: the same name leads to the same place.
        d.send(Msg::Do(Cmd::CloseTab));
        d.key(Key::F12, true);
        assert_eq!(d.state().caret, place);
        d.send(Msg::Do(Cmd::CloseTab));
        d.key(Key::F12, true);
        d.type_text("oops");
        d.key(Key::F12, true);
        assert_eq!(
            d.state().caret.map(|(line, _)| line),
            place.map(|(line, _)| line)
        );
        d.until("no check of it", |s| !s.checking);
        assert_eq!(d.state().problems, Vec::<String>::new());
    });
    assert_eq!(state.tabs.len(), 2, "{:?}", state.tabs);
    save(&image, "jump-prelude");
}

#[test]
fn text_in_the_prelude_can_be_found_and_leads_on() {
    let fixture = Fixture::new("jump-on");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        step(d, 1, 12);
        d.key(Key::F12, true);
        d.shortcut(Key::F, true, false);
        d.send(Msg::FieldText(0, "__put(".to_owned()));
        d.send(Msg::FormButton(0));
        let call = d.state().caret;
        d.key(Key::HOME, true);
        d.send(Msg::Do(Cmd::FindNext));
        assert_ne!(call, Some((1, 1)));
        // The caret is behind the parenthesis.
        d.key(Key::LEFT, true);
        d.key(Key::F12, true);
    });
    assert_eq!(state.current.as_deref(), Some("//prelude/playfields.rv"));
}

#[test]
fn nothing_happens_where_there_is_nothing_to_find() {
    let fixture = Fixture::new("jump-nothing");
    let config = fixture.config(None);
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.key(Key::F12, true);
        d.key(Key::F1, true);
        d.key(Key::F12, true);
    });
    assert_eq!(state.tabs.len(), 1);
}

#[test]
fn the_prelude_takes_no_breakpoints() {
    let fixture = Fixture::new("jump-breakpoints");
    let root = two_files(&fixture);
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        step(d, 1, 12);
        d.key(Key::F12, true);
        let place = d.state().caret;
        // The margin places the caret here, so the click did land in it.
        d.stage.click(222, 300);
        d.send(Msg::Tick);
        assert_ne!(d.state().caret, place);
        d.key(Key::F9, true);
    });
    assert_eq!(state.breakpoints, Vec::<String>::new());
}

/// The machine of the settings is a PC, and one of the files is only for a Mega Drive.
#[test]
fn a_file_for_a_machine_is_looked_at_for_that_machine() {
    let fixture = Fixture::new("versions");
    let root = two_files(&fixture);
    let own = "fn points() -> i32 { bonus() }\nfn bonus() -> i32 { 3 }\n";
    std::fs::write(root.join("src/points.md.rv"), own).unwrap();
    let config = fixture.config(Some(&root));
    drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        assert_eq!(d.state().problems, [""; 0]);
        step(d, 1, 25);
        d.key(Key::F12, true);
        assert_eq!(d.state().current.as_deref(), Some("src/points.rv"));
        let checks = d.state().checks;
        d.open("src/points.md.rv");
        d.checked();
        assert!(d.state().checks > checks);
        step(d, 0, 23);
        d.key(Key::F12, true);
        assert_eq!(d.state().caret, Some((2, 4)));
        // Whichever is shown, a mistake in it is told.
        d.type_text("x");
        d.open("src/main.rv");
        d.checked();
        let problems = d.state().problems;
        assert!(
            problems[0].starts_with("src/points.md.rv:1:"),
            "{problems:?}"
        );
    });
}
