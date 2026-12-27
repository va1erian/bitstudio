//! An open map whose file another program writes.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use bitstudio_editors::map::Tool;
use bitstudio_editors::{MapMsg, MapWindowMsg, ThingMsg};
use common::driver::{Driver, drive, saved_map};
use common::{Scratch, project};
use xui_core::Theme;
use xui_core::backend::{Event, TimerId};
use xui_core::message::{Key, Modifiers, MouseButton};

fn file(root: &Path) -> PathBuf {
    root.join("maps/level.map")
}

/// What "another program" does: adds `lines` to the map.
fn append(root: &Path, lines: &str) {
    let text = fs::read_to_string(file(root)).unwrap() + lines;
    fs::write(file(root), text).unwrap();
}

/// A project whose map has one thing.
fn with_thing(name: &str) -> Scratch {
    let scratch = project(name);
    append(&scratch.0, "thing ball 40 40\n");
    scratch
}

fn lines(root: &Path) -> Vec<String> {
    let things = saved_map(root).things;
    things.iter().map(ToString::to_string).collect()
}

fn check(driver: &Driver<'_, '_>) {
    driver.stage.emit(MapWindowMsg::CheckFile);
}

/// Chooses the thing at `x`, `y` with the things tool.
fn choose(driver: &Driver<'_, '_>, x: i32, y: i32) {
    driver.send(MapMsg::Tool(Tool::Things));
    driver.click(driver.spot(x, y));
}

fn nudge(driver: &Driver<'_, '_>) {
    driver.send(MapMsg::Thing(ThingMsg::Nudge(1, 0)));
}

#[test]
fn an_unchanged_map_is_read_again_and_edited_on() {
    let scratch = with_thing("outside-read");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        append(&root, "thing bell 80 40\n");
        // The window's own timer is what notices.
        driver.stage.inject(Event::Timer { id: TimerId(0) });
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        choose(driver, 80, 40);
        nudge(driver);
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40", "thing bell 88 40"]);
}

#[test]
fn saving_and_reloading_pictures_read_an_unchanged_map_too() {
    for (name, message) in [
        ("outside-save", MapMsg::Save),
        ("outside-assets", MapMsg::ReloadTiles),
    ] {
        let scratch = with_thing(name);
        let root = scratch.0.clone();
        drive(&scratch.0, Theme::light(), None, move |driver| {
            append(&root, "thing bell 80 40\n");
            driver.send(message);
            // Nothing was asked, so the window takes edits.
            choose(driver, 80, 40);
            nudge(driver);
            driver.send(MapMsg::Save);
        });
        let wanted = ["thing ball 40 40", "thing bell 88 40"];
        assert_eq!(lines(&scratch.0), wanted, "{name}");
    }
}

#[test]
fn a_map_with_unsaved_changes_is_kept_and_asks() {
    let scratch = with_thing("outside-dirty");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        choose(driver, 40, 40);
        nudge(driver);
        append(&root, "thing bell 80 40\n");
        check(driver);
        driver.send(MapMsg::ReloadTiles);
        assert!(driver.view(|view| view.has_unsaved_changes()));
        driver.send(MapMsg::Save);
    });
    let wanted = ["thing ball 40 40", "thing bell 80 40"];
    assert_eq!(lines(&scratch.0), wanted, "left alone");
}

#[test]
fn the_history_of_the_old_map_is_not_undone_into_the_new_one() {
    let scratch = with_thing("outside-history");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        choose(driver, 40, 40);
        nudge(driver);
        // The editor's own save is no change from outside: the step stays.
        driver.send(MapMsg::Save);
        check(driver);
        driver.send(MapMsg::Undo);
        assert!(driver.view(|view| view.has_unsaved_changes()));
        driver.send(MapMsg::Redo);
        append(&root, "thing bell 80 40\n");
        check(driver);
        driver.send(MapMsg::Undo);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
    });
}

#[test]
fn the_same_map_written_differently_keeps_the_history() {
    let scratch = with_thing("outside-same");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        choose(driver, 40, 40);
        nudge(driver);
        driver.send(MapMsg::Save);
        let text = fs::read_to_string(file(&root)).unwrap();
        fs::write(file(&root), text.replace('\n', "\r\n")).unwrap();
        check(driver);
        driver.send(MapMsg::Undo);
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40"]);
}

#[test]
fn the_chosen_thing_and_the_view_survive() {
    let scratch = project("outside-selection");
    // In the middle of the level, which stays in sight when zoomed in.
    append(&scratch.0, "thing ball 200 160\n");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        driver.send(MapMsg::Zoom(1));
        choose(driver, 200, 160);
        let before = driver.spot(200, 160);
        // A thing goes in front of the chosen one, which moves down the list.
        let text = fs::read_to_string(file(&root)).unwrap();
        let text = text.replace("thing ball", "thing bell 240 160\nthing ball");
        fs::write(file(&root), text).unwrap();
        check(driver);
        assert_eq!(driver.spot(200, 160), before);
        nudge(driver);
        driver.send(MapMsg::Save);
    });
    let wanted = ["thing bell 240 160", "thing ball 208 160"];
    assert_eq!(lines(&scratch.0), wanted);
}

#[test]
fn a_file_that_is_gone_or_broken_for_a_moment_loses_nothing() {
    let scratch = with_thing("outside-broken");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        let good = fs::read_to_string(file(&root)).unwrap();
        fs::remove_file(file(&root)).unwrap();
        check(driver);
        fs::write(file(&root), "map 2 2\n0 0\n").unwrap();
        check(driver);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        fs::write(file(&root), good + "thing bell 80 40\n").unwrap();
        check(driver);
        choose(driver, 80, 40);
        nudge(driver);
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40", "thing bell 88 40"]);
}

#[test]
fn a_drag_holds_the_map_until_it_ends() {
    let scratch = with_thing("outside-drag");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        let (x, y) = driver.spot(40, 40);
        driver.stage.inject(Event::MouseDown {
            x,
            y,
            button: MouseButton::Left,
            modifiers: Modifiers::NONE,
        });
        append(&root, "thing bell 80 40\n");
        check(driver);
        let (x, y) = driver.spot(120, 40);
        let modifiers = Modifiers::NONE;
        driver.stage.inject(Event::MouseMove { x, y, modifiers });
        driver.stage.inject(Event::MouseUp {
            x,
            y,
            button: MouseButton::Left,
            modifiers,
        });
        // The thing was still held, so the drag is a change to the old map.
        assert!(driver.view(|view| view.has_unsaved_changes()));
        driver.send(MapMsg::Save);
    });
    let wanted = ["thing ball 40 40", "thing bell 80 40"];
    assert_eq!(lines(&scratch.0), wanted, "left alone");
}

#[test]
fn a_field_that_only_has_the_keyboard_does_not_hold_the_map() {
    for field in ["x", "width"] {
        let scratch = with_thing(&format!("outside-focus-{field}"));
        let root = scratch.0.clone();
        drive(&scratch.0, Theme::light(), None, move |driver| {
            choose(driver, 40, 40);
            let at = driver.view(|view| {
                let ui = driver.stage.ui();
                match field {
                    "x" => view.place_point(ui),
                    _ => view.size_field_points(ui).map(|(width, _)| width),
                }
            });
            driver.click(at.unwrap());
            append(&root, "thing bell 80 40\n");
            check(driver);
            choose(driver, 80, 40);
            nudge(driver);
            driver.send(MapMsg::Save);
        });
        let wanted = ["thing ball 40 40", "thing bell 88 40"];
        assert_eq!(lines(&scratch.0), wanted, "{field}");
    }
}

#[test]
fn a_number_being_typed_is_a_change_of_its_own() {
    let scratch = with_thing("outside-typing");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        choose(driver, 40, 40);
        let at = driver.view(|view| view.place_point(driver.stage.ui()));
        driver.click(at.unwrap());
        driver.key(Key::END, false);
        driver.stage.inject(Event::Char('1'));
        append(&root, "thing bell 80 40\n");
        check(driver);
        assert!(driver.view(|view| view.has_unsaved_changes()));
    });
}

#[test]
fn one_goes_on_typing_when_the_map_has_changes_anyway() {
    let scratch = with_thing("outside-typing");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        choose(driver, 40, 40);
        nudge(driver);
        let before = fs::read_to_string(file(&root)).unwrap();
        append(&root, "thing bell 80 40\n");
        let point = driver.view(|view| view.place_point(driver.stage.ui()));
        let (x, y) = point.unwrap();
        driver.click((x - 15, y));
        driver.key(Key::END, false);
        for _ in 0..4 {
            driver.key(Key::BACK, false);
        }
        for letter in "123".chars() {
            driver.stage.inject(Event::Char(letter));
            check(driver);
        }
        driver.key(Key::RETURN, false);
        // It is as it was again, so that it can be saved over.
        fs::write(file(&root), before).unwrap();
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 123 40"]);
}
