//! Pasting through the host's system clipboard: what is offered, which copy is
//! the newest, and the question about a picture larger than the canvas.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use xui_core::message::{Key, MouseButton};
use xui_paint::Msg;
use xui_paint::model::{Bitmap, Tool};
use xui_paint::view::{Command, SystemClipboard};

use super::driver::*;

fn selection(observer: &Seen) -> Option<(i32, i32, u32, u32)> {
    observer.borrow().selection
}

/// A clipboard shared with other programs, in memory.
#[derive(Default)]
struct Fake {
    /// Refuses what the editor offers.
    refuses: bool,
    /// Cannot be read.
    unreadable: Cell<bool>,
    held: RefCell<Option<Bitmap>>,
}

impl Fake {
    /// Another program copies `picture`.
    fn hold(&self, picture: Bitmap) {
        *self.held.borrow_mut() = Some(picture);
    }
}

impl SystemClipboard for Fake {
    fn offer(&self, picture: &Bitmap) -> Result<(), String> {
        if self.refuses {
            return Err("it is busy".to_string());
        }
        self.hold(picture.clone());
        Ok(())
    }
    fn request(&self) -> Result<Option<Bitmap>, String> {
        if self.unreadable.get() {
            return Err("it is busy".to_string());
        }
        Ok(self.held.borrow().clone())
    }
}

/// Selects the top-left 20 x 10 pixels and copies them.
fn copy_corner(stage: &Stg<'_>, parts: &Parts) {
    let a = &parts.areas;
    stage.emit(Msg::Tool(Tool::RectSelect));
    drag(
        stage,
        a.canvas_at(0, 0),
        a.canvas_at(19, 9),
        MouseButton::Left,
    );
    ctrl(stage, Key::C);
}

#[test]
fn a_copy_is_offered_and_the_newest_copy_is_pasted() {
    let fake = Rc::new(Fake::default());
    fake.hold(Bitmap::new(40, 40, RED));
    let sys = Rc::clone(&fake);
    session_with_clipboard(fake, move |stage, observer, parts| {
        copy_corner(stage, parts);
        assert_eq!(status(observer, 3), "Copied");
        let held = sys.held.borrow().as_ref().map(Bitmap::size);
        assert_eq!(held, Some((20, 10)));
        ctrl(stage, Key::V);
        assert_eq!(selection(observer), Some((0, 0, 20, 10)));
        press(stage, Key::ESCAPE);
        sys.hold(Bitmap::new(30, 20, BLUE));
        ctrl(stage, Key::V);
        assert_eq!(selection(observer), Some((0, 0, 30, 20)));
        press(stage, Key::ESCAPE);
        // Text copied elsewhere leaves the last picture to paste.
        *sys.held.borrow_mut() = None;
        ctrl(stage, Key::V);
        assert_eq!(selection(observer), Some((0, 0, 30, 20)));
    });
}

#[test]
fn a_refused_copy_is_reported_and_still_newer_than_what_was_there() {
    let fake = Rc::new(Fake {
        refuses: true,
        ..Fake::default()
    });
    fake.hold(Bitmap::new(40, 40, RED));
    let sys = Rc::clone(&fake);
    session_with_clipboard(fake, move |stage, observer, parts| {
        copy_corner(stage, parts);
        assert_eq!(
            status(observer, 3),
            "Copied, but only inside Paint: it is busy"
        );
        ctrl(stage, Key::V);
        assert_eq!(selection(observer), Some((0, 0, 20, 10)), "our own copy");
        press(stage, Key::ESCAPE);
        // Another program copies a different picture afterwards.
        sys.hold(Bitmap::new(30, 20, BLUE));
        ctrl(stage, Key::V);
        assert_eq!(selection(observer), Some((0, 0, 30, 20)));
    });
}

#[test]
fn a_clipboard_that_cannot_be_read_says_so() {
    let fake = Rc::new(Fake::default());
    fake.unreadable.set(true);
    session_with_clipboard(fake, |stage, observer, _| {
        ctrl(stage, Key::V);
        assert!(!observer.borrow().floating);
        assert_eq!(status(observer, 3), "Paste failed: it is busy");
    });
}

#[test]
fn a_picture_from_another_app_pastes_and_an_oversized_one_asks_first() {
    let sys = Rc::new(Fake::default());
    sys.hold(Bitmap::new(400, 300, RED));
    session_with_clipboard(sys, |stage, observer, _| {
        // 400 x 300 does not fit 320 x 240: Esc cancels the paste.
        ctrl(stage, Key::V);
        assert!(!observer.borrow().floating, "the dialog is waiting");
        press(stage, Key::ESCAPE);
        assert!(!observer.borrow().floating, "Esc is a real cancel");
        assert_eq!(status(observer, 1), "320 x 240");
        // Keep size pastes it hanging over the edge.
        ctrl(stage, Key::V);
        stage.emit(Msg::PasteKeep);
        assert!(observer.borrow().floating);
        assert_eq!(status(observer, 1), "320 x 240  sel 320x240");
        press(stage, Key::ESCAPE);
        assert!(!observer.borrow().floating);
        // Enter expands the canvas to fit.
        ctrl(stage, Key::V);
        press(stage, Key::RETURN);
        assert!(observer.borrow().floating);
        assert_eq!(status(observer, 1), "400 x 300  sel 400x300");
        press(stage, Key::RIGHT);
        press(stage, Key::ESCAPE);
        assert!(!observer.borrow().floating, "the canvas has the keyboard");
    });
}

#[test]
fn paste_into_new_layer_and_new_image_through_the_menu_keys() {
    let sys = Rc::new(Fake::default());
    sys.hold(Bitmap::new(30, 20, RED));
    session_with_clipboard(sys, |stage, observer, _| {
        stage.emit(Msg::Command(Command::PasteNewLayer));
        assert!(observer.borrow().floating);
        press(stage, Key::RETURN);
        ctrl(stage, Key::Z);
        assert!(!observer.borrow().floating);
        stage.emit(Msg::Command(Command::PasteNewImage));
        // The undone layer paste left changes, so the guard asks first.
        assert_eq!(status(observer, 1), "320 x 240", "waiting for the answer");
        dont_save(stage);
        assert_eq!(status(observer, 1), "30 x 20");
        assert!(
            !observer.borrow().can_undo,
            "a new image starts a new history"
        );
    });
}
