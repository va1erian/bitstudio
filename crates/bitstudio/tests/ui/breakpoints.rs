//! Setting breakpoints in the editors, and how they follow the text.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use std::path::PathBuf;
use xui::Theme;
use xui::message::Key;

const CODE: &str = "on start {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n}\n";

/// Where the margin beside line `line` (counting from 1) is, while the first
/// lines are in view.
fn margin(line: i32) -> (i32, i32) {
    (222, 109 + 16 * (line - 1))
}

/// A starter project with [`CODE`] as its source.
fn project(label: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new(label);
    let root = fixture.starter();
    std::fs::write(root.join("src/main.rv"), CODE).unwrap();
    (fixture, root)
}

fn click_margin(d: &Driver, line: i32) {
    let (x, y) = margin(line);
    d.stage.click(x, y);
}

fn at(d: &Driver) -> Vec<String> {
    d.state().breakpoints
}

/// Selects `name` in the explorer.
fn select(d: &Driver, name: &str) {
    let row = d.state().files.iter().position(|f| f == name);
    d.send(Msg::TreeSelect(row.expect("the file is listed")));
}

/// Runs `step` in a window with the project open and checked.
fn opened(label: &str, step: impl FnOnce(&Driver<'_, '_>, PathBuf) + 'static) {
    let (fixture, root) = project(label);
    let folder = root.clone();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            step(d, folder);
        },
    );
}

#[test]
fn the_margin_and_f9_toggle_them() {
    opened("bp-toggle", |d, _| {
        click_margin(d, 3);
        assert_eq!(at(d), ["src/main.rv:3"]);
        click_margin(d, 2);
        assert_eq!(at(d), ["src/main.rv:2", "src/main.rv:3"]);
        click_margin(d, 3);
        assert_eq!(at(d), ["src/main.rv:2"]);
        // The clicks left the caret on the first line.
        d.key(Key::F9, true);
        assert_eq!(at(d), ["src/main.rv:1", "src/main.rv:2"]);
        d.key(Key::F9, true);
        assert_eq!(at(d), ["src/main.rv:2"]);
        d.send(Msg::Do(Cmd::RemoveBreakpoints));
        assert!(at(d).is_empty());
    });
}

#[test]
fn shift_f9_asks_for_the_condition() {
    opened("bp-condition", |d, _| {
        d.key(Key::DOWN, true);
        d.shortcut(Key::F9, false, true);
        assert_eq!(d.state().form.as_deref(), Some("Breakpoint condition"));
        d.send(Msg::FormButton(1));
        assert!(at(d).is_empty(), "cancelled");
        d.shortcut(Key::F9, false, true);
        d.send(Msg::FieldText(0, "lives == 0".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(at(d), ["src/main.rv:2 if lives == 0"]);
        d.shortcut(Key::F9, false, true);
        d.send(Msg::FieldText(0, String::new()));
        d.send(Msg::FormButton(0));
        assert_eq!(at(d), ["src/main.rv:2"]);
    });
}

#[test]
fn they_follow_typing_and_undo() {
    opened("bp-typing", |d, _| {
        click_margin(d, 3);
        // Enter at the end of the line above, which is indented.
        d.key(Key::DOWN, true);
        d.key(Key::END, true);
        d.key(Key::RETURN, true);
        assert_eq!(at(d), ["src/main.rv:4"]);
        d.send(Msg::Do(Cmd::Undo));
        assert_eq!(at(d), ["src/main.rv:3"]);
        // Enter at the end of the line itself leaves it.
        d.key(Key::DOWN, true);
        d.key(Key::END, true);
        d.key(Key::RETURN, true);
        assert_eq!(at(d), ["src/main.rv:3"]);
        d.send(Msg::Do(Cmd::Undo));
        // Enter before the line's first word, and before its indentation.
        d.key(Key::HOME, true);
        d.key(Key::RETURN, true);
        assert_eq!(at(d), ["src/main.rv:4"]);
        d.send(Msg::Do(Cmd::Undo));
        d.key(Key::HOME, true);
        d.key(Key::HOME, true);
        d.key(Key::RETURN, true);
        assert_eq!(at(d), ["src/main.rv:4"]);
    });
}

#[test]
fn a_file_read_again_moves_them_and_discarding_moves_them_back() {
    opened("bp-reload", |d, root| {
        click_margin(d, 3);
        let longer = format!("// new\n{CODE}");
        std::fs::write(root.join("src/main.rv"), longer).unwrap();
        d.shortcut(Key::S, true, false);
        assert_eq!(at(d), ["src/main.rv:4"]);
        d.type_text("\n");
        assert_eq!(at(d), ["src/main.rv:5"]);
        d.send(Msg::Do(Cmd::CloseTab));
        d.send(Msg::FormButton(1));
        assert!(d.state().tabs.is_empty(), "discarded");
        assert_eq!(at(d), ["src/main.rv:4"]);
    });
}

#[test]
fn renaming_and_deleting_the_file_and_closing_the_project() {
    opened("bp-files", |d, _| {
        click_margin(d, 3);
        select(d, "src/main.rv");
        d.send(Msg::Do(Cmd::Rename));
        d.send(Msg::FieldText(0, "src/game.rv".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(at(d), ["src/game.rv:3"]);
        select(d, "src/game.rv");
        d.send(Msg::Do(Cmd::Delete));
        d.send(Msg::FormButton(0));
        assert!(at(d).is_empty());
        d.send(Msg::Do(Cmd::NewFile));
        d.send(Msg::FormButton(0));
        d.key(Key::F9, true);
        assert_eq!(at(d).len(), 1);
        d.send(Msg::Do(Cmd::CloseProject));
        assert!(at(d).is_empty());
    });
}

#[test]
fn sound_files_have_none() {
    opened("bp-sound", |d, _| {
        d.open("src/sound.snd");
        assert_eq!(d.state().current.as_deref(), Some("src/sound.snd"));
        d.key(Key::F9, true);
        d.shortcut(Key::F9, false, true);
        assert_eq!(d.state().form, None);
        d.send(Msg::Face(false));
        click_margin(d, 2);
        d.key(Key::F9, true);
        assert!(at(d).is_empty());
    });
}

#[test]
fn breakpoints_show_beside_a_problem() {
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        let fixture = Fixture::new("bp-shot");
        let root = fixture.starter();
        let main = root.join("src/main.rv");
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::write(&main, text.replace("score += 10;", "scroe += 10;")).unwrap();
        let (image, state) = drive(theme, fixture.config(Some(&root)), |d: &Driver| {
            d.checked();
            d.send(Msg::Problem(0));
            d.key(Key::F9, true);
            d.key(Key::UP, true);
            d.key(Key::UP, true);
            d.shortcut(Key::F9, false, true);
            d.send(Msg::FieldText(0, "score > 0".to_owned()));
            d.send(Msg::FormButton(0));
        });
        assert_eq!(state.breakpoints.len(), 2);
        assert!(!state.problems.is_empty());
        save(&image, &format!("breakpoints-{name}"));
    }
}
