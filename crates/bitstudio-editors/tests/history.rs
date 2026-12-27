//! What one step of the map editor's history is when things are moved.

mod common;

use std::fs;
use std::path::Path;

use bitstudio_editors::MapMsg;
use bitstudio_editors::map::Tool;
use common::driver::{Driver, drive, saved_map};
use common::{Scratch, project};
use xui_core::Theme;
use xui_core::message::{Key, MouseButton};

/// A project whose program has a thing to place.
fn with_code(name: &str) -> Scratch {
    let scratch = project(name);
    fs::create_dir_all(scratch.0.join("src")).unwrap();
    let code = "@place fn ball(x: i16, y: i16) {}\n";
    fs::write(scratch.0.join("src/main.rv"), code).unwrap();
    scratch
}

/// The things of the map as it would be saved now.
fn things(driver: &Driver<'_, '_>, root: &Path) -> Vec<String> {
    driver.send(MapMsg::Save);
    let things = saved_map(root).things;
    things.iter().map(ToString::to_string).collect()
}

fn press(driver: &Driver<'_, '_>, key: Key, times: usize) {
    for _ in 0..times {
        driver.key(key, false);
    }
}

fn undo(driver: &Driver<'_, '_>) {
    driver.send(MapMsg::Undo);
}

#[test]
fn a_long_way_by_the_arrow_keys_is_one_step() {
    let scratch = with_code("history-long");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        // Paint, place, and move by 120 presses, as in the report.
        driver.click(driver.cell(2, 2));
        driver.send(MapMsg::Save);
        let painted = saved_map(&root).cells;
        assert_ne!(painted, common::level().cells);
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(40, 40));
        let placed = things(driver, &root);
        press(driver, Key::RIGHT, 60);
        press(driver, Key::DOWN, 60);
        undo(driver);
        assert_eq!(things(driver, &root), placed);
        undo(driver);
        assert_eq!(things(driver, &root), Vec::<String>::new());
        undo(driver);
        assert_eq!(saved_map(&root).cells, painted, "still there");
        driver.send(MapMsg::Save);
        assert_eq!(saved_map(&root).to_text(), common::level().to_text());
    });
}

/// Places two things on the grid of 8 pixels, the second chosen.
fn two_things(driver: &Driver<'_, '_>) {
    driver.send(MapMsg::Tool(Tool::Things));
    driver.click(driver.spot(40, 40));
    driver.click(driver.spot(120, 40));
}

/// Chooses the thing at `x`, 40 without moving it.
fn choose(driver: &Driver<'_, '_>, x: i32) {
    let at = driver.spot(x, 40);
    driver.drag(MouseButton::Left, at, at);
}

/// The x of each thing.
fn places(driver: &Driver<'_, '_>, root: &Path) -> Vec<String> {
    let lines = things(driver, root);
    let x = |line: &String| line.split(' ').nth(2).unwrap().to_owned();
    lines.iter().map(x).collect()
}

#[test]
fn choosing_saving_painting_and_undoing_each_begin_a_new_step() {
    let scratch = with_code("history-breaks");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        two_things(driver);
        press(driver, Key::RIGHT, 2);
        // Another thing and back again.
        choose(driver, 40);
        choose(driver, 136);
        press(driver, Key::RIGHT, 2);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "136"], "chosen anew");
        // The save just made ends a run.
        press(driver, Key::RIGHT, 1);
        driver.send(MapMsg::Save);
        press(driver, Key::RIGHT, 1);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "144"], "saved");
        driver.send(MapMsg::Redo);
        press(driver, Key::RIGHT, 1);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "152"], "undone and redone");
        press(driver, Key::RIGHT, 1);
        driver.send(MapMsg::Tool(Tool::Pencil));
        driver.click(driver.cell(2, 20));
        driver.send(MapMsg::Tool(Tool::Things));
        press(driver, Key::RIGHT, 1);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "160"], "painted");
    });
}

#[test]
fn a_run_back_to_where_it_began_leaves_no_step() {
    let scratch = with_code("history-back");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        two_things(driver);
        press(driver, Key::RIGHT, 3);
        press(driver, Key::LEFT, 3);
        // What is undone is the placing of the second thing.
        undo(driver);
        assert_eq!(places(driver, &root), ["40"]);
    });
}

#[test]
fn drags_and_arrow_keys_that_follow_each_other_are_one_step() {
    let scratch = with_code("history-drag");
    let root = scratch.0.clone();
    drive(&scratch.0, Theme::light(), None, move |driver| {
        two_things(driver);
        press(driver, Key::RIGHT, 1);
        for (from, to) in [(128, 160), (160, 200)] {
            let (from, to) = (driver.spot(from, 40), driver.spot(to, 40));
            driver.drag(MouseButton::Left, from, to);
        }
        press(driver, Key::RIGHT, 2);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "120"]);
        // Dragging the other thing is a step of its own.
        driver.send(MapMsg::Redo);
        let (from, to) = (driver.spot(40, 40), driver.spot(80, 40));
        driver.drag(MouseButton::Left, from, to);
        undo(driver);
        assert_eq!(places(driver, &root), ["40", "216"]);
    });
}
