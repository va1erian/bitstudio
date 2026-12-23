//! Pasting through the host's system clipboard: what is offered, which copy is
//! the newest, and the question about a picture larger than the canvas.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::message::{Key, MouseButton};
use xui_paint::Msg;
use xui_paint::model::{Bitmap, Tool};
use xui_paint::view::{Command, SystemClipboard};

use super::driver::*;

fn selection(observer: &Seen) -> Option<(i32, i32, u32, u32)> {
    observer.borrow().selection
}

/// A system clipboard that keeps what it is given in memory.
struct Fake {
    max: usize,
    offered: RefCell<Option<Vec<u8>>>,
    foreign: RefCell<Option<Vec<u8>>>,
}

impl Fake {
    fn new(max: usize) -> Rc<Fake> {
        Rc::new(Fake {
            max,
            offered: RefCell::new(None),
            foreign: RefCell::new(None),
        })
    }
}

impl SystemClipboard for Fake {
    fn max_bytes(&self) -> usize {
        self.max
    }
    fn offer_png(&self, png: &[u8]) {
        *self.offered.borrow_mut() = Some(png.to_vec());
    }
    fn request_png(&self) -> Option<Vec<u8>> {
        self.offered
            .borrow()
            .clone()
            .or_else(|| self.foreign.borrow().clone())
    }
}

#[test]
fn a_small_copy_is_offered_as_png_and_a_big_one_stays_in_the_app() {
    let small = Fake::new(8 * 1024);
    let sys = Rc::clone(&small);
    session_with_clipboard(small, move |stage, observer, parts| {
        let a = &parts.areas;
        stage.emit(Msg::Tool(Tool::RectSelect));
        drag(
            stage,
            a.canvas_at(0, 0),
            a.canvas_at(19, 9),
            MouseButton::Left,
        );
        ctrl(stage, Key::C);
        let png = sys.offered.borrow().clone().expect("offered");
        let decoded = Bitmap::decode(&png).unwrap();
        assert_eq!(decoded.size(), (20, 10));
        assert_eq!(status(observer, 3), "Copied");
    });

    // A cap too small for any picture: nothing is offered, and a picture
    // another application copied earlier does not win over our newer copy.
    let tiny = Fake::new(10);
    *tiny.foreign.borrow_mut() = Some(Bitmap::new(40, 40, RED).encode_png().unwrap());
    let sys = Rc::clone(&tiny);
    session_with_clipboard(tiny, move |stage, observer, parts| {
        let a = &parts.areas;
        stage.emit(Msg::Tool(Tool::RectSelect));
        drag(
            stage,
            a.canvas_at(0, 0),
            a.canvas_at(19, 9),
            MouseButton::Left,
        );
        ctrl(stage, Key::C);
        assert!(sys.offered.borrow().is_none(), "too big to offer");
        ctrl(stage, Key::V);
        assert_eq!(
            selection(observer),
            Some((0, 0, 20, 10)),
            "our own copy, not the foreign one"
        );
    });
}

#[test]
fn a_picture_another_app_copies_after_our_big_copy_is_pasted() {
    let tiny = Fake::new(10);
    *tiny.foreign.borrow_mut() = Some(Bitmap::new(40, 40, RED).encode_png().unwrap());
    let sys = Rc::clone(&tiny);
    session_with_clipboard(tiny, move |stage, observer, parts| {
        let a = &parts.areas;
        stage.emit(Msg::Tool(Tool::RectSelect));
        drag(
            stage,
            a.canvas_at(0, 0),
            a.canvas_at(19, 9),
            MouseButton::Left,
        );
        ctrl(stage, Key::C);
        // Another application copies a different picture afterwards.
        *sys.foreign.borrow_mut() = Some(Bitmap::new(30, 20, BLUE).encode_png().unwrap());
        ctrl(stage, Key::V);
        assert_eq!(
            selection(observer),
            Some((0, 0, 30, 20)),
            "the newer foreign picture wins over our too-big copy"
        );
    });
}

#[test]
fn a_picture_from_another_app_pastes_and_an_oversized_one_asks_first() {
    let sys = Fake::new(8 * 1024);
    *sys.foreign.borrow_mut() = Some(Bitmap::new(400, 300, RED).encode_png().unwrap());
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
    let sys = Fake::new(8 * 1024);
    *sys.foreign.borrow_mut() = Some(Bitmap::new(30, 20, RED).encode_png().unwrap());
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
