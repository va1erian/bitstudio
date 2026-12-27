//! Showing the thing on a line of the map's file, where a problem was found.

mod common;

use std::fs;
use std::path::Path;

use bitstudio_editors::map::Tool;
use bitstudio_editors::{MapMsg, ThingMsg, open_map};
use common::driver::{drive, saved_map};
use common::{Scratch, child, project, with_host};
use xui_core::Theme;
use xui_core::backend::Event;
use xui_core::message::{Key, Modifiers};

/// A project whose map has two things, the second far to the right, and the
/// line of the file that one is on.
fn with_things(name: &str) -> (Scratch, usize) {
    let scratch = project(name);
    let path = scratch.0.join("maps/level.map");
    let text = fs::read_to_string(&path).unwrap() + "thing ball 40 40\nthing nope 432 240\n";
    let line = text.lines().count();
    fs::write(&path, text).unwrap();
    (scratch, line)
}

fn lines(root: &Path) -> Vec<String> {
    let things = saved_map(root).things;
    things.iter().map(ToString::to_string).collect()
}

#[test]
fn the_thing_on_the_line_is_chosen_and_brought_into_view() {
    let (scratch, line) = with_things("reveal");
    drive(&scratch.0, Theme::light(), None, move |driver| {
        let ui = driver.stage.ui();
        driver.send(MapMsg::Zoom(3));
        assert!(driver.view(|view| view.spot_point(ui, 432, 240)).is_none());
        driver.send(MapMsg::ShowLine(line));
        assert_eq!(driver.view(|view| view.tool()), Tool::Things);
        assert!(driver.view(|view| view.spot_point(ui, 432, 240)).is_some());
        driver.send(MapMsg::Thing(ThingMsg::Delete));
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40"]);
}

#[test]
fn a_map_with_changes_of_its_own_still_finds_the_thing() {
    let (scratch, line) = with_things("reveal-dirty");
    drive(&scratch.0, Theme::light(), None, move |driver| {
        // The first thing goes, so the second is no longer at its place.
        driver.send(MapMsg::ShowLine(line - 1));
        driver.send(MapMsg::Thing(ThingMsg::Delete));
        driver.send(MapMsg::ShowLine(line));
        driver.send(MapMsg::Thing(ThingMsg::Delete));
        // A line without a thing chooses nothing.
        driver.send(MapMsg::ShowLine(1));
        driver.send(MapMsg::Thing(ThingMsg::Delete));
        driver.send(MapMsg::Save);
    });
    assert!(lines(&scratch.0).is_empty(), "{:?}", lines(&scratch.0));
}

#[test]
fn an_editor_window_takes_the_line() {
    let (scratch, line) = with_things("reveal-window");
    let root = scratch.0.clone();
    with_host(Theme::light(), move |backend, ui| {
        let window = open_map(ui, &root, root.join("maps/level.map"), |_| {}).unwrap();
        let child = child();
        backend.pump(child);
        window.show_line(line);
        backend.pump(child);
        for (key, ctrl) in [(Key::DELETE, false), (Key::S, true)] {
            let modifiers = Modifiers {
                ctrl,
                ..Modifiers::NONE
            };
            backend.inject(
                child,
                Event::KeyDown {
                    key,
                    modifiers,
                    repeat: 1,
                    system: false,
                },
            );
            backend.pump(child);
        }
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40"]);
}

#[test]
fn showing_a_thing_does_not_make_it_the_next_to_place() {
    let (scratch, line) = with_things("reveal-next");
    fs::create_dir_all(scratch.0.join("src")).unwrap();
    let code = "@place fn ball(x: i16, y: i16) {}\n";
    fs::write(scratch.0.join("src/main.rv"), code).unwrap();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        driver.send(MapMsg::ShowLine(line));
        driver.send(MapMsg::Thing(ThingMsg::Delete));
        driver.click(driver.spot(80, 80));
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 40 40", "thing ball 80 80"]);
}
