//! Saving over a file that another program changed.

mod common;

use std::fs;
use std::path::Path;

use bitstudio_editors::{MapFile, MapMsg, MapWindow, MapWindowMsg, PictureWindow};
use common::{ball, project, read_picture, snapshot_path, write_picture};
use rivet_mir::Target;
use xui_canvas::snapshot::{Snapshot, SnapshotError, render_with};
use xui_core::backend::BackendError;
use xui_core::widget::TaskDialogAction;
use xui_core::{Dip, Theme};
use xui_paint::Msg;
use xui_paint::model::{Mods, Side};
use xui_paint::view::CanvasMsg;

/// A window that closed itself has no frame left to capture.
fn finished<T: std::fmt::Debug>(outcome: Result<T, SnapshotError>) {
    assert!(
        matches!(outcome, Ok(_) | Err(SnapshotError::NoFrame)),
        "{outcome:?}"
    );
}

/// The map as "another program" leaves it.
fn theirs(path: &Path) -> String {
    let text = format!("# theirs\n{}", fs::read_to_string(path).unwrap());
    fs::write(path, &text).unwrap();
    text
}

/// Changes the file behind an open map, saves, answers with `command`, saves
/// again and returns what they wrote and what the file then holds.
fn map_conflict(name: &str, command: usize) -> (String, String) {
    let scratch = project(name);
    let path = scratch.0.join("maps/level.map");
    let file = MapFile::load(&scratch.0, &path).unwrap();
    let (saved, seen) = (
        path.clone(),
        std::sync::Arc::new(std::sync::Mutex::new(String::new())),
    );
    let written = std::sync::Arc::clone(&seen);
    finished(render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| MapWindow::build(ui, file, |_| {}),
        move |stage| {
            // Only a map with changes of its own has anything to ask about.
            stage.emit(MapWindowMsg::View(MapMsg::TileSet(0)));
            let text = theirs(&saved);
            stage.emit(MapWindowMsg::View(MapMsg::Save));
            assert_eq!(fs::read_to_string(&saved).unwrap(), text, "left alone");
            *written.lock().unwrap() = text;
            let answer = TaskDialogAction::Command(command);
            stage.emit(MapWindowMsg::Answer(answer));
            stage.emit(MapWindowMsg::View(MapMsg::Save));
        },
    ));
    let text = seen.lock().unwrap().clone();
    (text, fs::read_to_string(&path).unwrap())
}

#[test]
fn a_changed_map_can_be_overwritten() {
    let (theirs, now) = map_conflict("map-overwrite", 0);
    assert!(theirs.starts_with("# theirs"));
    assert!(!now.starts_with("# theirs"), "ours replaced it");
}

#[test]
fn a_changed_map_can_be_read_again() {
    let (theirs, now) = map_conflict("map-reload", 1);
    assert_eq!(
        now, theirs,
        "their version was taken up and saved unchanged"
    );
}

/// The same for a picture: returns their pixels and the file's afterwards.
fn picture_conflict(name: &str, command: usize) -> (Vec<[u8; 4]>, Vec<[u8; 4]>) {
    let scratch = project(name);
    let path = scratch.0.join("gfx/ball.png");
    write_picture(&path, 16, 16, ball);
    let (build, other) = (path.clone(), path.clone());
    finished(render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| {
            PictureWindow::build(ui, build, Target::MegaDrive, |_| {})
                .map_err(|error| BackendError::Other(error.to_string()))
        },
        move |stage| {
            write_picture(&other, 16, 16, |_, _| [1, 2, 3, 255]);
            stage.emit(Msg::Save);
            let kept = read_picture(&other);
            assert_eq!(kept.pixels[0], [1, 2, 3, 255], "left alone");
            stage.emit(Msg::Unsaved(TaskDialogAction::Command(command)));
            stage.emit(Msg::Save);
        },
    ));
    let theirs = vec![[1, 2, 3, 255]; 256];
    (theirs, read_picture(&path).pixels)
}

#[test]
fn a_changed_picture_can_be_overwritten() {
    let (theirs, now) = picture_conflict("png-overwrite", 0);
    assert_ne!(now, theirs);
}

#[test]
fn a_changed_picture_can_be_read_again() {
    let (theirs, now) = picture_conflict("png-reload", 1);
    assert_eq!(now, theirs);
}

#[test]
fn a_map_changed_before_closing_stays_open_until_answered() {
    let scratch = project("map-closing");
    let path = scratch.0.join("maps/level.map");
    let file = MapFile::load(&scratch.0, &path).unwrap();
    let saved = path.clone();
    let outcome = render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| MapWindow::build(ui, file, |_| {}),
        move |stage| {
            stage.emit(MapWindowMsg::View(MapMsg::TileSet(0)));
            let text = theirs(&saved);
            stage.emit(MapWindowMsg::Close);
            stage.emit(MapWindowMsg::Answer(TaskDialogAction::Command(0)));
            assert_eq!(fs::read_to_string(&saved).unwrap(), text, "left alone");
            assert!(stage.ui().capture().is_ok(), "still open");
            stage.emit(MapWindowMsg::Answer(TaskDialogAction::Command(0)));
        },
    );
    assert!(
        matches!(outcome, Err(SnapshotError::NoFrame)),
        "{outcome:?}"
    );
    let now = fs::read_to_string(&path).unwrap();
    assert!(!now.contains("theirs") && !now.contains("# tiles"), "{now}");
}

#[test]
fn a_picture_changed_before_closing_stays_open_until_answered() {
    let scratch = project("png-closing");
    let path = scratch.0.join("gfx/ball.png");
    write_picture(&path, 16, 16, ball);
    let (build, other) = (path.clone(), path.clone());
    let outcome = render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| {
            PictureWindow::build(ui, build, Target::MegaDrive, |_| {})
                .map_err(|error| BackendError::Other(error.to_string()))
        },
        move |stage| {
            stage.emit(Msg::Tool(xui_paint::Tool::Pencil));
            let (x, y, side) = (0, 0, Side::Primary);
            let mods = Mods::default();
            stage.emit(Msg::Canvas(CanvasMsg::Down { x, y, side, mods }));
            stage.emit(Msg::Canvas(CanvasMsg::Up { x, y, mods }));
            write_picture(&other, 16, 16, |_, _| [1, 2, 3, 255]);
            stage.emit(Msg::Quit);
            stage.emit(Msg::Unsaved(TaskDialogAction::Command(0)));
            assert_eq!(read_picture(&other).pixels[0], [1, 2, 3, 255]);
            assert!(stage.ui().capture().is_ok(), "still open");
            stage.emit(Msg::Unsaved(TaskDialogAction::Command(0)));
        },
    );
    assert!(
        matches!(outcome, Err(SnapshotError::NoFrame)),
        "{outcome:?}"
    );
    assert_eq!(read_picture(&path).pixels[0], [0, 0, 0, 255], "the dot");
}

#[test]
fn a_save_that_cannot_read_the_file_says_so_and_asks_nothing() {
    let scratch = project("map-unreadable");
    let path = scratch.0.join("maps/level.map");
    let file = MapFile::load(&scratch.0, &path).unwrap();
    let saved = path.clone();
    let outcome = render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| MapWindow::build(ui, file, |_| {}),
        move |stage| {
            fs::remove_file(&saved).unwrap();
            fs::create_dir(&saved).unwrap();
            stage.emit(MapWindowMsg::View(MapMsg::Save));
            let png = stage.ui().capture().unwrap();
            png.save_png(snapshot_path("map-unreadable.png")).unwrap();
        },
    );
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn snapshots_of_the_changed_file_question() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let scratch = project("map-question");
        let path = scratch.0.join("maps/level.map");
        let file = MapFile::load(&scratch.0, &path).unwrap();
        let png = render_with(
            Snapshot::new(Dip(900.0), Dip(640.0)).theme(theme),
            move |ui| {
                ui.set_theme(theme);
                MapWindow::build(ui, file, |_| {})
            },
            move |stage| {
                stage.emit(MapWindowMsg::View(MapMsg::TileSet(0)));
                theirs(&path);
                stage.emit(MapWindowMsg::View(MapMsg::Save));
            },
        )
        .unwrap();
        png.save_png(snapshot_path(&format!("map-changed-{name}.png")))
            .unwrap();
    }
}
