//! Typing, saving, checking and closing.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use xui::Theme;
use xui::message::Key;

#[test]
fn typing_checks_the_project_marks_it_unsaved_and_saves() {
    let fixture = Fixture::new("typing");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    let before = std::fs::read_to_string(&main).unwrap();
    let path = main.clone();
    let (_, state) = drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            // The caret starts before the first comment.
            d.type_text("oops\n");
            d.until("a problem", |s| !s.problems.is_empty() && !s.checking);
            assert_eq!(d.state().tabs, [("src/main.rv".to_owned(), true)]);
            d.shortcut(Key::S, true, false);
            assert_eq!(d.state().tabs, [("src/main.rv".to_owned(), false)]);
            assert!(
                std::fs::read_to_string(&path)
                    .unwrap()
                    .starts_with("oops\n")
            );
            d.send(Msg::Do(Cmd::Undo));
            d.send(Msg::Do(Cmd::Undo));
        },
    );
    assert!(state.tabs[0].1, "undone text is unsaved again");
    assert_ne!(std::fs::read_to_string(main).unwrap(), before);
}

#[test]
fn completion_offers_the_methods_of_a_playfield() {
    let fixture = Fixture::new("completion");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    std::fs::write(&main, "on start {\n    \n}\n").unwrap();
    let path = main.clone();
    let (image, _) = drive(
        Theme::dark(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.key(Key::DOWN, true);
            d.key(Key::END, true);
            d.type_text("front.nu\n");
            d.shortcut(Key::S, true, false);
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("front.number"), "{text}");
            // Leave the popup open for the picture.
            d.type_text("(); back.");
        },
    );
    save(&image, "completion-dark");
}

#[test]
fn closing_an_unsaved_tab_asks_first() {
    let fixture = Fixture::new("closing");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    let before = std::fs::read_to_string(&main).unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.type_text("x");
        d.shortcut(Key::W, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        // Escape cancels and keeps the tab.
        d.key(Key::ESCAPE, true);
        assert_eq!(d.state().form, None);
        assert_eq!(d.state().tabs.len(), 1);
        d.send(Msg::Do(Cmd::Exit));
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        d.send(Msg::FormButton(2));
        d.send(Msg::Do(Cmd::CloseTab));
        d.send(Msg::FormButton(1));
        assert!(d.state().tabs.is_empty(), "discarded");
    });
    assert_eq!(std::fs::read_to_string(main).unwrap(), before);
}

#[test]
fn a_binary_file_and_a_deleted_one_are_reported() {
    let fixture = Fixture::new("binary");
    let root = fixture.starter();
    std::fs::write(root.join("blob.bin"), [0xff, 0, 1]).unwrap();
    std::fs::write(root.join("gone.txt"), "x").unwrap();
    let folder = root.clone();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            let row = |name: &str| d.state().files.iter().position(|f| f == name).unwrap();
            d.send(Msg::TreeActivate(row("blob.bin")));
            assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
            d.send(Msg::FormButton(0));
            std::fs::remove_file(folder.join("gone.txt")).unwrap();
            d.send(Msg::TreeActivate(row("gone.txt")));
            assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
        },
    );
}

#[test]
fn find_selects_the_next_occurrence() {
    let fixture = Fixture::new("find");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    std::fs::write(&main, "// one two one\n").unwrap();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.shortcut(Key::F, true, false);
            assert_eq!(d.state().form.as_deref(), Some("Find"));
            d.send(Msg::FieldText(0, "one".to_owned()));
            d.send(Msg::FormButton(0));
            d.key(Key::F3, true);
            // Typing replaces the selection, which is the second occurrence.
            d.type_text("six");
            d.shortcut(Key::S, true, false);
            assert_eq!(std::fs::read_to_string(&main).unwrap(), "// one two six\n");
        },
    );
}

#[test]
fn typing_goes_on_after_a_form_closes() {
    let fixture = Fixture::new("after-form");
    let root = fixture.starter();
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::About));
        d.type_text("a");
        assert!(!d.state().tabs[0].1, "the form keeps the keys");
        d.send(Msg::FormButton(0));
        d.type_text("b");
    });
    assert!(state.tabs[0].1, "the editor has the keys again");
}

#[test]
fn what_nothing_uses_is_a_warning_and_the_game_is_still_measured() {
    let fixture = Fixture::new("warning");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    std::fs::write(&main, "fn idle() { }\non start { }\n").unwrap();
    let (image, state) = drive(
        Theme::dark(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.until("the sizes", |s| !s.memory.is_empty());
        },
    );
    let [warning] = &state.problems[..] else {
        panic!("{:?}", state.problems);
    };
    assert!(warning.starts_with("src/main.rv:1:4: warning: nothing uses"));
    save(&image, "warning");
}
