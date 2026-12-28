//! Placing things with the map editor, and looking at a level with the camera.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use bitstudio_editors::map::Tool;
use bitstudio_editors::{Guide, MapMsg, MapWindowMsg, ThingMsg};
use common::driver::{Driver, drive, drive_in, saved_map};
use common::{Scratch, project};
use rivet_assets::Life;
use xui_core::Theme;
use xui_core::backend::Event;
use xui_core::message::{Key, MouseButton};

const CODE: &str = r#"
let BALL = image("gfx/ball.png", 16, 16);
@place(again, BALL, 0, -8, -8) fn ball(x: i16, y: i16, speed: i16 = 2, name: u8) {}
@place(always) fn bell(x: i16, y: i16) {}
@place fn spring(x: i16, y: i16, up: i16 = 4) -> Entity { none }
"#;

fn with_code(name: &str) -> Scratch {
    let scratch = project(name);
    fs::create_dir_all(scratch.0.join("src")).unwrap();
    fs::write(scratch.0.join("src/main.rv"), CODE).unwrap();
    scratch
}

fn lines(root: &Path) -> Vec<String> {
    let things = saved_map(root).things;
    things.iter().map(ToString::to_string).collect()
}

fn send(driver: &Driver<'_, '_>, msg: ThingMsg) {
    driver.send(MapMsg::Thing(msg));
}

#[test]
fn things_are_placed_moved_copied_and_taken_away() {
    let scratch = with_code("place");
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.click(driver.cell(2, 2));
        driver.send(MapMsg::Undo);
        driver.send(MapMsg::Tool(Tool::Things));
        // On the grid of 8 pixels, whatever pixel is clicked.
        driver.click(driver.spot(45, 50));
        // Taken 3 pixels beside its place, it does not jump.
        driver.drag(MouseButton::Left, driver.spot(43, 48), driver.spot(83, 64));
        send(driver, ThingMsg::Kind(1));
        driver.click(driver.spot(161, 100));
        driver.click(driver.spot(200, 100));
        driver.key(Key::DELETE, false);
        // The first is the next one now, and a click places another.
        driver.drag(MouseButton::Right, driver.spot(80, 64), driver.spot(80, 64));
        driver.click(driver.spot(240, 40));
        driver.key(Key::RIGHT, false);
        driver.key(Key::DOWN, false);
        driver.key(Key::S, true);
    });
    let wanted = ["thing ball 80 64", "thing bell 160 96", "thing ball 248 48"];
    assert_eq!(lines(&scratch.0), wanted);
}

#[test]
fn a_click_only_chooses() {
    let scratch = with_code("choose");
    let path = scratch.0.join("maps/level.map");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text + "# My bell.\nthing bell 45 46\n").unwrap();
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        // Off the grid, and the pointer is not quite still.
        let (x, y) = driver.spot(45, 46);
        driver.drag(MouseButton::Left, (x, y), (x + 2, y + 1));
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        // The list marks a bell now, so that is what comes next.
        driver.click(driver.spot(120, 96));
        // One like the first, without its comment.
        driver.drag(MouseButton::Right, driver.spot(45, 46), driver.spot(45, 46));
        driver.click(driver.spot(160, 96));
        // Not shown as chosen with the pencil, it is not deleted.
        driver.send(MapMsg::Tool(Tool::Pencil));
        driver.key(Key::DELETE, false);
        driver.send(MapMsg::Save);
    });
    let wanted = ["thing bell 45 46", "thing bell 120 96", "thing bell 160 96"];
    assert_eq!(lines(&scratch.0), wanted);
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("# My bell.").count(), 1);
}

#[test]
fn closing_takes_a_number_that_is_being_typed() {
    let scratch = with_code("closing");
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(80, 48));
        driver.send(MapMsg::Save);
        let (x, y) = driver
            .view(|view| view.place_point(driver.stage.ui()))
            .unwrap();
        driver.click((x, y));
        driver.stage.inject(Event::Char('0'));
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        driver.stage.emit(MapWindowMsg::Close);
        assert!(driver.view(|view| view.has_unsaved_changes()));
    });
}

#[test]
fn undo_and_redo_take_each_change_of_a_thing_as_a_step() {
    let scratch = with_code("things-undo");
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(40, 48));
        driver.drag(MouseButton::Left, driver.spot(40, 48), driver.spot(80, 48));
        send(driver, ThingMsg::Life(3));
        for _ in 0..3 {
            driver.key(Key::Z, true);
        }
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        for _ in 0..2 {
            driver.key(Key::Y, true);
        }
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ball 80 48"]);
}

#[test]
fn values_are_typed_and_letters_do_not_choose_tools_meanwhile() {
    let scratch = with_code("values");
    let shot = Some("things-values.png".to_string());
    drive(&scratch.0, Theme::light(), shot, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(80, 48));
        send(driver, ThingMsg::Life(2));
        let field = |index| driver.view(|view| view.value_point(driver.stage.ui(), index));
        driver.stage.ui().capture().unwrap();
        for (index, text) in [(1, "PIP"), (0, "7")] {
            driver.click(field(index).expect("the field shows"));
            driver.key(Key::END, false);
            driver.key(Key::BACK, false);
            driver.key(Key::P, false);
            for c in text.chars() {
                driver.stage.inject(Event::Char(c));
            }
        }
        assert_eq!(field(2), None, "a ball has two values");
        assert_eq!(driver.view(|view| view.tool()), Tool::Things);
        driver.send(MapMsg::Save);
    });
    let wanted = ["thing ball 80 48 again name=PIP speed=7"];
    assert_eq!(lines(&scratch.0), wanted);
    assert_eq!(saved_map(&scratch.0).things[0].spec.life, Some(Life::Again));
}

#[test]
fn a_call_is_kept_as_it_is_written_and_can_be_typed() {
    let scratch = with_code("calls");
    let path = scratch.0.join("maps/level.map");
    let text = fs::read_to_string(&path).unwrap();
    let call = "thing ball 40 48 name=warp(Area::Lake,  1, \"a b\") speed=3  # out\n";
    fs::write(&path, format!("{text}{call}thing ball 120 96 name=1\n")).unwrap();
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(120, 96));
        driver.stage.ui().capture().unwrap();
        let field = driver.view(|view| view.value_point(driver.stage.ui(), 1));
        driver.click(field.expect("the field shows"));
        driver.key(Key::END, false);
        driver.key(Key::BACK, false);
        for c in "go(1, 2)".chars() {
            driver.stage.inject(Event::Char(c));
        }
        driver.send(MapMsg::Save);
    });
    let saved = fs::read_to_string(&path).unwrap();
    let typed = "thing ball 120 96 name=go(1, 2)\n";
    assert_eq!(saved, format!("{text}{call}{typed}"));
}

#[test]
fn the_camera_shows_what_is_there() {
    let scratch = with_code("camera");
    let path = scratch.0.join("maps/level.map");
    let mut text = fs::read_to_string(&path).unwrap();
    text += "margin 16\nthing ball 40 40 name=1\nthing ball 340 40 name=2\nthing bell 430 200\n";
    fs::write(&path, text).unwrap();
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let shot = Some(format!("things-camera-{name}.png"));
        drive(&scratch.0, theme, shot, |driver| {
            let alive = || driver.view(|view| view.alive());
            driver.send(MapMsg::Guide(1));
            assert_eq!(Guide::ALL[1].pixels(), Some((256, 224)));
            driver.send(MapMsg::Tool(Tool::Camera));
            assert_eq!(alive(), (2, 3), "the first ball, and the bell always");
            // The second ball is 16 pixels beyond the right edge at x = 324 - 256.
            driver.drag(
                MouseButton::Left,
                driver.spot(100, 100),
                driver.spot(168, 100),
            );
            assert_eq!(alive(), (1, 3));
            driver.key(Key::RIGHT, false);
            assert_eq!(alive(), (2, 3));
        });
    }
}

#[test]
fn a_map_without_code_and_code_without_a_kind_are_no_trouble() {
    let scratch = project("no-code");
    let path = scratch.0.join("maps/level.map");
    let text = fs::read_to_string(&path).unwrap() + "thing ghost 40 40 a=1\n";
    fs::write(&path, text).unwrap();
    drive(&scratch.0, Theme::light(), None, |driver| {
        driver.send(MapMsg::Tool(Tool::Things));
        driver.click(driver.spot(200, 100));
        driver.drag(MouseButton::Left, driver.spot(40, 40), driver.spot(56, 40));
        send(driver, ThingMsg::Value(0));
        send(driver, ThingMsg::Kind(5));
        driver.send(MapMsg::Resize);
        driver.send(MapMsg::Save);
    });
    assert_eq!(lines(&scratch.0), ["thing ghost 56 40 a=1"]);
}

/// The levels of the examples, for a person to look at.
#[test]
fn snapshots_of_the_examples() {
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for (example, map, tool, spot) in [
        ("tether", "dusk/3c", Tool::Things, (300, 150)),
        ("tether", "dusk/3c", Tool::Camera, (280, 110)),
        ("rally", "world", Tool::Things, (300, 150)),
        ("bricks", "level1", Tool::Pencil, (20, 20)),
        ("emberfall", "village", Tool::Camera, (180, 110)),
    ] {
        let root = examples.join(example);
        let shot = Some(format!("level-{example}-{}.png", tool.label()));
        let file = format!("maps/{map}.map");
        drive_in(
            (1400.0, 860.0),
            &root,
            &file,
            Theme::dark(),
            shot,
            move |driver| {
                driver.send(MapMsg::Tool(tool));
                if tool == Tool::Camera {
                    driver.click(driver.spot(spot.0, spot.1));
                } else {
                    let (x, y) = driver.spot(spot.0, spot.1);
                    driver.stage.hover(x, y);
                }
            },
        );
    }
}
