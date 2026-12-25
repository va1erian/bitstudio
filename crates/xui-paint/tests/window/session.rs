//! Moving the editor to another window.

use std::cell::RefCell;
use std::rc::Rc;

use xui_canvas::snapshot::{Snapshot, render_with};
use xui_core::Dip;
use xui_core::app::{App, Ui};
use xui_core::message::{Key, MouseButton};
use xui_paint::model::Tool;
use xui_paint::view::{Command, PaintApp, PreviewMsg, Session, Setup, menu_item};
use xui_paint::{Msg, Storage};

use super::driver::*;

type Slot = Rc<RefCell<Option<Session>>>;

/// A host that puts the state in a slot when it is told to move the editor.
struct Host {
    paint: PaintApp,
    left: Slot,
}

impl App for Host {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ui: &mut Ui<Msg>) {
        if msg == Msg::Move {
            *self.left.borrow_mut() = Some(self.paint.leave(ui));
        } else if self.left.borrow().is_none() {
            self.paint.update(msg, ui);
        }
    }
}

/// Runs `step` in one editor and gives back what it leaves.
fn leave(step: impl FnOnce(&Stg<'_>, &Seen, (i32, i32)) + 'static) -> Slot {
    let slot = Slot::default();
    let (left, seen) = (Rc::clone(&slot), Seen::default());
    let observer = Rc::clone(&seen);
    let canvas = Rc::new(RefCell::new(None));
    let node = Rc::clone(&canvas);
    render_with(
        Snapshot::new(Dip(WIDTH as f32), Dip(HEIGHT as f32)),
        move |ui| {
            let setup = Setup::new(Rc::new(OnePicture::default())).with_observer(observer);
            let paint = PaintApp::build_with(ui, setup.with_move("&Detach"))?;
            *node.borrow_mut() = Some(paint.canvas().id());
            Ok(Host { paint, left })
        },
        move |stage| {
            let area = stage.ui().bounds(canvas.borrow().unwrap());
            let start = Areas { canvas: area }.canvas_at(0, 0);
            step(stage, &seen, start);
            stage.emit(Msg::Move);
        },
    )
    .unwrap();
    slot
}

fn resumed(slot: &Slot) -> Setup {
    Setup::new(Rc::new(OnePicture::default())).with_session(Rc::clone(slot))
}

#[test]
fn a_moved_editor_keeps_the_picture_the_history_and_the_view() {
    let slot = leave(|stage, seen, (x, y)| {
        stage.emit(Msg::Palette {
            color: RED,
            side: xui_paint::model::Side::Primary,
        });
        stage.emit(Msg::Tool(Tool::Fill));
        click(stage, (x + 5, y + 5), MouseButton::Left);
        stage.emit(Msg::AddSwatch);
        stage.emit(Msg::Command(Command::TileGrid));
        stage.emit(Msg::Command(Command::MapPreview));
        stage.emit(Msg::Preview(PreviewMsg::Fill));
        // Zoomed until the picture no longer fits.
        (0..6).for_each(|_| stage.emit(Msg::Command(Command::ZoomIn)));
        assert!(seen.borrow().dirty);
    });
    let taken = Rc::clone(&slot);
    let image = session_of(
        resumed(&slot),
        |_| {},
        move |stage, seen, parts| {
            assert!(taken.borrow().is_none(), "there is one editor of it");
            stage.emit(Msg::Hint(None));
            let state = seen.borrow().clone();
            assert!(state.dirty && state.can_undo);
            assert_eq!((state.tool, state.primary), (Tool::Fill, RED));
            assert!(state.zoom_percent > 200, "{}", state.zoom_percent);
            assert!(is_checked(parts, Command::TileGrid));
            assert!(is_checked(parts, Command::MapPreview));
            assert!(state.title.contains('*'), "{}", state.title);
        },
    );
    assert!(is(&image, 300, 300, RED), "the picture is drawn");
    assert!(is(&image, 520, 480, RED), "and the map has its tiles");
    // The new editor can undo what the old one did.
    session_of(
        resumed(&leave(|stage, _, at| {
            click(stage, (at.0 + 5, at.1 + 5), MouseButton::Left);
        })),
        |_| {},
        |stage, seen, _| {
            ctrl(stage, Key::Z);
            assert!(!seen.borrow().dirty && !seen.borrow().can_undo);
            stage.emit(Msg::Redo);
            assert!(seen.borrow().dirty);
        },
    );
}

#[test]
fn an_open_dialog_is_cancelled_before_the_move() {
    let slot = leave(|stage, seen, _| {
        stage.emit(Msg::EditColor(xui_paint::model::Side::Primary));
        stage.emit(Msg::ColorEditing(RED));
        assert!(seen.borrow().editing.is_some());
    });
    session_of(
        resumed(&slot),
        |_| {},
        |stage, seen, _| {
            stage.emit(Msg::Hint(None));
            assert_eq!(seen.borrow().primary, BLACK, "the edit was not kept");
            assert_eq!(seen.borrow().editing, None);
        },
    );
}

/// A store that counts its saves.
#[derive(Default)]
struct Counting(std::cell::Cell<u32>);

impl Storage for Counting {
    fn save(&self, _: &[u8]) -> Result<(), String> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        None
    }
}

#[test]
fn withheld_messages_have_no_row_and_no_key() {
    let store = Rc::new(Counting::default());
    let count = Rc::clone(&store);
    let setup = Setup::new(store).without(&[Msg::Save]);
    session_of(
        setup,
        |_| {},
        move |stage, _, parts| {
            ctrl(stage, Key::S);
            assert_eq!(count.0.get(), 0);
            let row = |msg| parts.menu.is_enabled(menu_item(msg).unwrap());
            assert!(!row(Msg::Save) && row(Msg::Open));
        },
    );
}
