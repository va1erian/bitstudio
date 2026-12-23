//! A picture moved between a widget of the host's window and a window.

mod common;

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use bitstudio_editors::{OnMove, Picture, PictureCommand, PictureTab, TabHooks};
use common::{Scratch, ball, capture, child, read_picture, with_host, write_picture};
use rivet_mir::Target;
use xui_canvas::OffscreenBackend;
use xui_core::Theme;
use xui_core::app::Ui;
use xui_core::arrange::{Handle, LayoutExt, build, column};
use xui_core::backend::{BackendError, Event, WindowId};
use xui_core::message::{Key, Modifiers, MouseButton};

type Moved = Rc<RefCell<Vec<Picture>>>;

fn on_move(moved: &Moved) -> OnMove {
    let moved = Rc::clone(moved);
    Rc::new(move |picture| moved.borrow_mut().push(picture))
}

/// Shows `picture` in the whole of the host's window.
fn widget(ui: &Ui<()>, picture: &Picture, moved: &Moved) -> Rc<PictureTab<()>> {
    let hooks = TabHooks {
        on_move: on_move(moved),
        on_dirty: Box::new(|| ()),
        on_close: Box::new(|| ()),
    };
    let (picture, handle) = (picture.clone(), Handle::new());
    let editor = build(move |ui: &Ui<()>| {
        let shown = picture.in_widget(ui, hooks);
        shown.map_err(|error| BackendError::Other(error.to_string()))
    });
    ui.root(column().child(editor.bind(&handle).fill(1)))
        .unwrap();
    ui.relayout();
    handle.get()
}

fn ctrl(backend: &OffscreenBackend, window: WindowId, key: Key) {
    let modifiers = Modifiers {
        ctrl: true,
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
        let picture = Picture::open(&path, Target::Snes, |_| {}).unwrap();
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
        tab.run(PictureCommand::Undo);
        assert!(!tab.has_unsaved_changes(), "the window's step is undone");
        tab.run(PictureCommand::Redo);
        assert!(tab.has_unsaved_changes());

        tab.run(PictureCommand::Move);
        let given = moved.borrow_mut().pop().expect("given up again");
        // The editor that gave it up has no say any more.
        tab.save();
        assert_eq!(fs::read(&path).unwrap(), original);

        let window = given.in_window(ui, on_move(&moved)).unwrap();
        let second = WindowId::from_raw(3);
        backend.pump(second);
        assert!(window.has_unsaved_changes());
        ctrl(backend, second, Key::S);
        assert!(!window.has_unsaved_changes());
        let saved = read_picture(&path);
        assert_eq!((saved.width, saved.height), (16, 16));
        assert_ne!(fs::read(&path).unwrap(), original, "the dot is saved");
        window.request_close();
        backend.pump(second);
        assert_eq!(backend.window_count(), 1);
    });
}
