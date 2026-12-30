//! Editors moved between a widget of the host's window and a window.

mod common;

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use bitstudio_editors::{Asset, EditorCommand, EditorTab, EditorWindow, OnMove, TabHooks};
use common::{Scratch, ball, capture, child, project, read_picture, with_host, write_picture};
use rivet_mir::Target;
use xui_canvas::OffscreenBackend;
use xui_core::Theme;
use xui_core::app::Ui;
use xui_core::arrange::{Handle, LayoutExt, build, column};
use xui_core::backend::{BackendError, Event, WindowId};
use xui_core::message::{Key, Modifiers, MouseButton};

type Moved = Rc<RefCell<Vec<Asset>>>;

fn on_move(moved: &Moved) -> OnMove {
    let moved = Rc::clone(moved);
    Rc::new(move |asset| moved.borrow_mut().push(asset))
}

/// Shows `asset` in the whole of the host's window.
fn widget(ui: &Ui<()>, asset: &Asset, moved: &Moved) -> Rc<EditorTab<()>> {
    let hooks = TabHooks {
        on_move: on_move(moved),
        on_dirty: Box::new(|| ()),
        on_close: Box::new(|| ()),
    };
    let (asset, handle) = (asset.clone(), Handle::new());
    let editor = build(move |ui: &Ui<()>| {
        let shown = asset.in_widget(ui, hooks);
        shown.map_err(|error| BackendError::Other(error.to_string()))
    });
    ui.root(column().child(editor.bind(&handle).fill(1)))
        .unwrap();
    ui.relayout();
    handle.get()
}

fn press(backend: &OffscreenBackend, window: WindowId, key: Key, ctrl: bool) {
    let modifiers = Modifiers {
        ctrl,
        ..Modifiers::NONE
    };
    let event = Event::KeyDown {
        key,
        modifiers,
        repeat: 1,
        system: false,
    };
    backend.inject(window, event);
    backend.pump(window);
}

fn click(backend: &OffscreenBackend, window: WindowId, x: i32, y: i32) {
    let (button, modifiers) = (MouseButton::Left, Modifiers::NONE);
    let down = Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    };
    let up = Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    };
    backend.inject(window, down);
    backend.inject(window, up);
    backend.pump(window);
}

#[test]
fn a_picture_goes_to_a_window_and_back_with_what_was_drawn() {
    let scratch = Scratch::new("moving");
    let path = scratch.0.join("gfx/ball.png");
    write_picture(&path, 16, 16, ball);
    let original = fs::read(&path).unwrap();
    with_host(Theme::dark(), move |backend, ui| {
        let moved = Moved::default();
        let picture = Asset::picture(&path, Target::Snes, |_| {}).unwrap();
        let window = picture.in_window(ui, on_move(&moved)).unwrap();
        backend.pump(child());
        // The middle of the canvas.
        click(backend, child(), 400, 330);
        assert!(window.has_unsaved_changes());

        // The last row of the View menu.
        click(backend, child(), 129, 15);
        capture(backend, child(), "paint-attach-dark.png");
        click(backend, child(), 168, 228);
        assert!(!window.is_open(), "it closed without a question");
        let given = moved.borrow_mut().pop().expect("the picture was given up");
        assert_eq!(fs::read(&path).unwrap(), original);

        let tab = widget(ui, &given, &moved);
        assert!(tab.has_unsaved_changes(), "from the start");
        assert_eq!(tab.path(), path);
        tab.run(EditorCommand::Undo);
        assert!(!tab.has_unsaved_changes(), "the window's step is undone");
        tab.run(EditorCommand::Redo);
        assert!(tab.has_unsaved_changes());

        tab.run(EditorCommand::Move);
        let given = moved.borrow_mut().pop().expect("given up again");
        // The editor that gave it up has no say any more.
        tab.save();
        assert_eq!(fs::read(&path).unwrap(), original);

        let window = given.in_window(ui, on_move(&moved)).unwrap();
        let second = WindowId::from_raw(3);
        backend.pump(second);
        assert!(window.has_unsaved_changes());
        press(backend, second, Key::S, true);
        assert!(!window.has_unsaved_changes());
        let saved = read_picture(&path);
        assert_eq!((saved.width, saved.height), (16, 16));
        assert_ne!(fs::read(&path).unwrap(), original, "the dot is saved");
        window.request_close();
        backend.pump(second);
        assert_eq!(backend.window_count(), 1);
    });
}

/// Presses "As a tab" in `window`, the last button of its first bar. Where that is depends on
/// the system's font.
fn press_as_a_tab(backend: &OffscreenBackend, id: WindowId, window: &EditorWindow) {
    for x in (0..1100).rev().step_by(20) {
        if window.is_open() {
            click(backend, id, x, 22);
        }
    }
}

/// Deletes what is on `line` of the file, takes its editor from a window to a tab, a window and
/// a tab again, and saves it there.
fn goes_around(asset: Asset, line: usize, shot: &'static str) {
    let path = asset.path().to_owned();
    let original = fs::read_to_string(&path).unwrap();
    let gone = original.lines().nth(line - 1).unwrap().to_owned();
    with_host(Theme::dark(), move |backend, ui| {
        let moved = Moved::default();
        let window = asset.in_window(ui, on_move(&moved)).unwrap();
        backend.pump(child());
        window.show_line(line);
        press(backend, child(), Key::DELETE, false);
        assert!(window.has_unsaved_changes());
        capture(backend, child(), shot);
        press_as_a_tab(backend, child(), &window);
        assert!(!window.is_open(), "it closed without a question");
        let given = moved.borrow_mut().pop().expect("the file was given up");

        let tab = widget(ui, &given, &moved);
        assert!(tab.has_unsaved_changes(), "from the start");
        tab.run(EditorCommand::Undo);
        assert!(!tab.has_unsaved_changes(), "the window's step is undone");
        tab.run(EditorCommand::Move);
        let given = moved.borrow_mut().pop().expect("given up again");
        // The editor that gave it up has no say any more.
        tab.run(EditorCommand::Redo);

        let second = WindowId::from_raw(3);
        let window = given.in_window(ui, on_move(&moved)).unwrap();
        backend.pump(second);
        assert!(!window.has_unsaved_changes());
        press(backend, second, Key::Y, true);
        assert!(window.has_unsaved_changes(), "the step can be redone");
        press_as_a_tab(backend, second, &window);
        let given = moved.borrow_mut().pop().expect("and once more");

        let tab = widget(ui, &given, &moved);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert!(tab.save());
        assert!(!tab.has_unsaved_changes());
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains(&gone), "it is still there: {text}");
    });
}

#[test]
fn a_map_goes_around_with_its_changes() {
    let scratch = project("moving-map");
    let path = scratch.0.join("maps/level.map");
    let text = fs::read_to_string(&path).unwrap() + "thing nope 40 55\n";
    fs::write(&path, &text).unwrap();
    let asset = Asset::map(&scratch.0, &path, |_| {}).unwrap();
    goes_around(asset, text.lines().count(), "map-attach-dark.png");
}

/// A square, whose first corner is far off.
const MESH: &str = "point a -5.5 0 0\npoint b 0 1 0\npoint c 1 1 0\npoint d 1 0 0\n\
                    face a b c #ff0000\nface b c d #ff0000\n";

#[test]
fn a_mesh_goes_around_with_its_changes() {
    let scratch = Scratch::new("moving-mesh");
    let path = scratch.0.join("square.mesh");
    fs::write(&path, MESH).unwrap();
    let asset = Asset::mesh(&scratch.0, &path, |_| {}).unwrap();
    goes_around(asset, 5, "mesh-attach-dark.png");
}

#[test]
fn a_level_goes_around_with_its_changes() {
    let scratch = Scratch::new("moving-level");
    fs::write(scratch.0.join("square.mesh"), MESH).unwrap();
    let path = scratch.0.join("yard.level");
    let text = "mesh square square.mesh\nput square 0 0 0\nthing gem 5.5 0 0\n";
    fs::write(&path, text).unwrap();
    let asset = Asset::level(&scratch.0, &path, |_| {}).unwrap();
    goes_around(asset, 3, "level-attach-dark.png");
}
