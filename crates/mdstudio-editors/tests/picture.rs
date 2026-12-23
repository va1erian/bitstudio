//! The picture editor, driven without a real window.

mod common;

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use common::{Scratch, ball, capture, child, read_picture, with_host, write_picture};
use mdstudio_editors::{PictureWindow, create_picture, open_picture};
use xui_canvas::snapshot::{Snapshot, SnapshotError, render_with, try_render};
use xui_core::backend::BackendError;
use xui_core::{Dip, Theme};
use xui_paint::Msg;
use xui_paint::model::{Mods, Side};
use xui_paint::view::CanvasMsg;

type Saves = Rc<RefCell<Vec<PathBuf>>>;

fn sprite(scratch: &Scratch) -> PathBuf {
    let path = scratch.0.join("gfx/ball.png");
    write_picture(&path, 16, 16, ball);
    path
}

/// Draws one dot with the pencil (the default tool may be a brush).
fn dot(x: i32, y: i32) -> [Msg; 4] {
    [
        Msg::Tool(xui_paint::Tool::Pencil),
        Msg::Canvas(CanvasMsg::Down {
            x,
            y,
            side: Side::Primary,
            mods: Mods::default(),
        }),
        Msg::Canvas(CanvasMsg::Up {
            x,
            y,
            mods: Mods::default(),
        }),
        Msg::Canvas(CanvasMsg::View),
    ]
}

/// Runs `messages` through a picture window on `path`, returning whether it
/// then had unsaved changes and the paths reported saved.
fn drive(path: PathBuf, messages: Vec<Msg>) -> (bool, Vec<PathBuf>) {
    let saves = Saves::default();
    let dirty = Rc::new(RefCell::new(None));
    let (report, flag) = (Rc::clone(&saves), Rc::clone(&dirty));
    let seen = Rc::new(RefCell::new(false));
    let result = Rc::clone(&seen);
    let outcome = render_with(
        Snapshot::new(Dip(900.0), Dip(640.0)),
        move |ui| {
            let app = PictureWindow::build(ui, path, move |saved| {
                report.borrow_mut().push(saved.to_path_buf());
            })
            .map_err(|error| BackendError::Other(error.to_string()))?;
            *flag.borrow_mut() = Some(app.observer());
            Ok(app)
        },
        move |stage| {
            for message in messages {
                stage.emit(message);
            }
            // The history says whether anything was drawn at all.
            *result.borrow_mut() = dirty.borrow().as_ref().unwrap().borrow().can_undo;
        },
    );
    // A window that closed itself has no frame left to capture.
    assert!(
        matches!(outcome, Ok(_) | Err(SnapshotError::NoFrame)),
        "{outcome:?}"
    );
    let drawn = *seen.borrow();
    let saves = saves.borrow().clone();
    (drawn, saves)
}

#[test]
fn saving_writes_the_same_file_and_keeps_alpha() {
    let scratch = Scratch::new("save");
    let path = sprite(&scratch);
    let before = read_picture(&path);

    let mut messages = dot(0, 0).to_vec();
    messages.push(Msg::Save);
    let (drawn, saves) = drive(path.clone(), messages);

    assert!(drawn);
    assert_eq!(saves, std::slice::from_ref(&path));
    let after = read_picture(&path);
    assert_eq!((after.width, after.height), (16, 16));
    assert_eq!(
        after.pixels[0],
        [0, 0, 0, 255],
        "the dot, in the primary colour"
    );
    assert_eq!(
        after.pixels[1..],
        before.pixels[1..],
        "nothing else changed"
    );
    assert!(
        after.pixels.iter().any(|p| p[3] == 96),
        "half-transparent kept"
    );
    assert_eq!(fs::read_dir(scratch.0.join("gfx")).unwrap().count(), 1);
}

#[test]
fn a_file_that_is_not_a_picture_is_not_opened() {
    let scratch = Scratch::new("bad");
    let path = scratch.0.join("gfx/bad.png");
    fs::write(&path, b"not a picture").unwrap();
    with_host(Theme::light(), move |backend, ui| {
        let error = open_picture(ui, &path, |_| {}).err().expect("refused");
        assert!(error.to_string().contains("bad.png"), "{error}");
        assert!(open_picture(ui, path.with_file_name("none.png"), |_| {}).is_err());
        // A readable picture that Save would turn into a PNG under its name.
        let bmp = path.with_file_name("old.bmp");
        let model = xui_paint::Model::new(2, 2);
        let bytes = model.save_bytes(xui_paint::model::Format::Bmp).unwrap();
        fs::write(&bmp, bytes).unwrap();
        assert!(open_picture(ui, &bmp, |_| {}).is_err());
        assert_eq!(backend.window_count(), 1);
        assert_eq!(fs::read(&path).unwrap(), b"not a picture");
    });
}

#[test]
fn a_new_picture_is_transparent_and_never_overwrites() {
    let scratch = Scratch::new("create");
    let path = scratch.0.join("gfx/new.png");
    create_picture(&path, 24, 8).unwrap();
    let picture = read_picture(&path);
    assert_eq!((picture.width, picture.height), (24, 8));
    assert!(picture.pixels.iter().all(|p| p[3] == 0));
    assert!(create_picture(&path, 8, 8).is_err());
    assert_eq!(read_picture(&path).width, 24);
    assert!(create_picture(&scratch.0.join("gfx/huge.png"), 4096, 8).is_err());
    assert!(create_picture(&scratch.0.join("gfx/none.png"), 0, 8).is_err());
}

#[test]
fn closing_an_untouched_window_closes_only_that_window() {
    let scratch = Scratch::new("close");
    let path = sprite(&scratch);
    with_host(Theme::light(), move |backend, ui| {
        let window = open_picture(ui, &path, |_| {}).unwrap();
        backend.pump(child());
        assert!(window.is_open() && !window.has_unsaved_changes());
        window.request_close();
        backend.pump(child());
        assert!(!window.is_open());
        assert_eq!(backend.window_count(), 1);
    });
}

#[test]
fn closing_a_changed_picture_asks_first() {
    let scratch = Scratch::new("ask");
    let path = sprite(&scratch);
    let original = fs::read(&path).unwrap();
    let mut messages = dot(0, 0).to_vec();
    messages.push(Msg::Quit);
    // Cancel keeps the window; the file is not touched until Save is chosen.
    messages.push(Msg::Unsaved(xui_core::widget::TaskDialogAction::Cancel));
    let (_, saves) = drive(path.clone(), messages.clone());
    assert!(saves.is_empty());
    assert_eq!(fs::read(&path).unwrap(), original);

    messages.pop();
    messages.push(Msg::Unsaved(xui_core::widget::TaskDialogAction::Command(0)));
    let (_, saves) = drive(path.clone(), messages);
    assert_eq!(saves, std::slice::from_ref(&path));
    assert_eq!(read_picture(&path).pixels[0], [0, 0, 0, 255]);
}

#[test]
fn snapshots_of_the_paint_window() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let scratch = Scratch::new("snap");
        let path = sprite(&scratch);
        let asked = path.clone();
        with_host(theme, move |backend, ui| {
            let window = open_picture(ui, &path, |_| {}).unwrap();
            backend.pump(child());
            capture(backend, child(), &format!("paint-{name}.png"));
            assert!(window.is_open());
            // Windows are registered per thread: close before the next host.
            window.request_close();
            backend.pump(child());
        });
        let prompt = try_render(
            Snapshot::new(Dip(900.0), Dip(640.0)).theme(theme),
            move |ui| {
                let app = PictureWindow::build(ui, asked, |_| {})
                    .map_err(|error| BackendError::Other(error.to_string()))?;
                for message in dot(0, 0) {
                    ui.emit(message);
                }
                ui.emit(Msg::Quit);
                Ok(app)
            },
        )
        .unwrap();
        prompt
            .save_png(common::snapshot_path(&format!("paint-unsaved-{name}.png")))
            .unwrap();
    }
}
