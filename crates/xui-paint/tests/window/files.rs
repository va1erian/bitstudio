//! The one file of the storage: reading it, saving to it, and what is asked
//! before the picture is lost.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use xui_core::message::{Key, MouseButton};
use xui_core::widget::TaskDialogAction;
use xui_paint::model::Bitmap;
use xui_paint::view::Setup;
use xui_paint::{Msg, Storage};

use super::driver::*;

/// The file `/a.png`.
#[derive(Default)]
struct File {
    bytes: RefCell<Option<Vec<u8>>>,
    /// Whether every write fails, as on a full disk.
    fail_writes: Cell<bool>,
}

impl File {
    fn decoded(&self) -> Bitmap {
        Bitmap::decode(self.bytes.borrow().as_ref().expect("written")).unwrap()
    }
}

impl Storage for File {
    fn save(&self, bytes: &[u8]) -> Result<(), String> {
        if self.fail_writes.get() {
            return Err("disk full".to_string());
        }
        *self.bytes.borrow_mut() = Some(bytes.to_vec());
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        self.bytes.borrow().clone()
    }

    fn path(&self) -> Option<PathBuf> {
        Some(PathBuf::from("/a.png"))
    }
}

/// Runs `step` in an editor of a file of `bytes`, which it has opened.
fn editing(bytes: Option<Vec<u8>>, step: impl FnOnce(&Stg<'_>, &Seen, &File, &dyn Fn()) + 'static) {
    let file = Rc::new(File::default());
    *file.bytes.borrow_mut() = bytes;
    session_of(
        Setup::new(Rc::clone(&file) as Rc<dyn Storage>),
        |_| {},
        move |stage, seen, parts| {
            stage.emit(Msg::Open);
            let at = parts.areas.picture((50, 30), (10, 10));
            step(stage, seen, &file, &|| click(stage, at, MouseButton::Left));
        },
    );
}

fn png() -> Option<Vec<u8>> {
    Some(Bitmap::white(50, 30).encode_png().unwrap())
}

fn title(seen: &Seen) -> String {
    seen.borrow().title.clone()
}

fn message(seen: &Seen) -> String {
    status(seen, 3)
}

fn layers(seen: &Seen) -> usize {
    seen.borrow().layers.len()
}

#[test]
fn the_file_is_opened_changed_and_saved() {
    editing(png(), |stage, seen, file, dot| {
        assert_eq!(status(seen, 1), "50 x 30");
        assert_eq!(title(seen), "a.png - Paint");
        assert!(!seen.borrow().can_undo, "opening starts a fresh history");
        dot();
        assert_eq!(title(seen), "a.png* - Paint");
        ctrl(stage, Key::S);
        assert_eq!(message(seen), "Saved");
        assert_eq!(title(seen), "a.png - Paint");
        assert_eq!(file.decoded().get(10, 10), Some(BLACK));
    });
}

#[test]
fn a_file_that_cannot_be_read_keeps_the_canvas() {
    for bytes in [None, Some(b"not a png".to_vec())] {
        editing(bytes, |_, seen, _, _| {
            assert!(message(seen).starts_with("Open failed"));
            assert_eq!(status(seen, 1), "320 x 240");
        });
    }
}

#[test]
fn reload_asks_about_changes_first() {
    editing(png(), |stage, seen, file, dot| {
        dot();
        stage.emit(Msg::Reload);
        press(stage, Key::ESCAPE);
        assert!(seen.borrow().dirty, "Cancel kept the picture");
        stage.emit(Msg::Reload);
        dont_save(stage);
        assert!(!seen.borrow().dirty && !seen.borrow().can_undo);
        assert_eq!(file.decoded().get(10, 10), Some(WHITE));
        // Save goes on with what was asked for once the file is written.
        dot();
        stage.emit(Msg::Reload);
        press(stage, Key::RETURN);
        assert_eq!(file.decoded().get(10, 10), Some(BLACK));
        assert_eq!(message(seen), "Opened");
        assert!(!seen.borrow().can_undo);
    });
}

#[test]
fn a_failed_save_keeps_the_picture_and_drops_what_waited() {
    editing(png(), |stage, seen, file, dot| {
        dot();
        file.fail_writes.set(true);
        stage.emit(Msg::Reload);
        press(stage, Key::RETURN);
        assert_eq!(message(seen), "Save failed: disk full");
        assert!(seen.borrow().dirty && seen.borrow().can_undo);
        file.fail_writes.set(false);
        ctrl(stage, Key::S);
        assert!(seen.borrow().can_undo, "only saved, not reloaded");
    });
}

#[test]
fn saved_layers_are_not_dropped_without_a_question() {
    editing(png(), |stage, seen, _, _| {
        ctrl_shift(stage, Key::N); // Add New Layer
        ctrl(stage, Key::S);
        assert!(!seen.borrow().dirty);
        assert!(message(seen).contains("without the 2 layers"));
        assert_eq!(layers(seen), 2, "the picture keeps them");
        stage.emit(Msg::Reload);
        press(stage, Key::ESCAPE);
        assert_eq!(layers(seen), 2);
        stage.emit(Msg::Reload);
        stage.emit(Msg::Unsaved(TaskDialogAction::Command(0)));
        assert_eq!(layers(seen), 1);
    });
}
