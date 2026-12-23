//! Image > Resize and Canvas Size, and the Adjustments: the instant ones and
//! the slider strips, whose preview must leave the document alone until OK.

use std::cell::Cell;
use std::rc::Rc;

use xui_core::image::Image;
use xui_core::message::{Key, MouseButton};
use xui_paint::Msg;
use xui_paint::model::{Anchor, Side, Tool};
use xui_paint::view::{CanvasSizeMsg, Command};

use super::driver::*;

const DOC: (u32, u32) = (320, 240);
const INSIDE: (i32, i32) = (100, 100);
const OUTSIDE: (i32, i32) = (250, 200);

fn history(observer: &Seen) -> (usize, usize) {
    observer.borrow().history
}

/// Runs `step`, then reads the colours the window shows at `picks`, pixels of
/// the `doc`-sized picture the step leaves.
fn shown<const N: usize>(
    doc: (u32, u32),
    picks: [(i32, i32); N],
    step: impl FnOnce(&Stg<'_>, &Seen, &Parts) + 'static,
) -> [[u8; 4]; N] {
    let placed = Rc::new(Cell::new(picks));
    let out = Rc::clone(&placed);
    let image: Image = session(move |stage, observer, parts| {
        step(stage, observer, parts);
        // A strip under the canvas makes it smaller, which moves the picture.
        let areas = Areas {
            canvas: stage.ui().bounds(parts.canvas),
        };
        out.set(picks.map(|at| areas.picture(doc, at)));
    });
    placed
        .get()
        .map(|(x, y)| image.pixel(x as u32, y as u32).expect("in the window"))
}

/// Fills the picture with `color`, in one step.
fn fill(stage: &Stg<'_>, parts: &Parts, color: [u8; 4]) {
    let side = Side::Primary;
    stage.emit(Msg::Palette { color, side });
    stage.emit(Msg::Tool(Tool::Fill));
    click(stage, parts.areas.canvas_at(5, 5), MouseButton::Left);
}

fn select(stage: &Stg<'_>, parts: &Parts, from: (i32, i32), to: (i32, i32)) {
    let at = |(x, y)| parts.areas.canvas_at(x, y);
    stage.emit(Msg::Tool(Tool::RectSelect));
    drag(stage, at(from), at(to), MouseButton::Left);
}

/// Opens the strip for `command` and clicks its first slider at `fraction` of
/// its length: the strip starts where the canvas now ends, its first row under
/// the frame's title, between an 84 px caption and a 56 px value.
fn open_and_slide(stage: &Stg<'_>, parts: &Parts, command: Command, fraction: f32) {
    stage.emit(Msg::Command(command));
    let canvas = stage.ui().bounds(parts.canvas);
    assert!(
        canvas.bottom < parts.areas.canvas.bottom,
        "the strip opened"
    );
    let (left, right) = (canvas.left + 104, canvas.right - 76);
    let x = left + ((right - left) as f32 * fraction) as i32;
    click(stage, (x, canvas.bottom + 46), MouseButton::Left);
}

fn near(a: [u8; 4], b: [u8; 4], tolerance: u8) -> bool {
    (0..3).all(|c| a[c].abs_diff(b[c]) <= tolerance)
}

#[test]
fn the_instant_adjustments_apply_through_their_keys() {
    let [inverted] = shown(DOC, [INSIDE], |stage, observer, _| {
        ctrl_shift(stage, Key::I);
        assert_eq!(history(observer), (1, 1), "one step");
        assert_eq!(status(observer, 3), "Invert Colors");
    });
    assert_eq!(inverted, BLACK);

    // Red becomes its luma grey (Rec. 601: 76).
    let [grey] = shown(DOC, [INSIDE], |stage, _, parts| {
        fill(stage, parts, RED);
        ctrl_shift(stage, Key::G);
    });
    assert!(near(grey, [76, 76, 76, 255], 2), "{grey:?}");

    let [warm] = shown(DOC, [INSIDE], |stage, _, _| ctrl_shift(stage, Key::E));
    assert!(warm[0] >= warm[1] && warm[1] > warm[2], "{warm:?}");
}

#[test]
fn adjustments_are_clipped_to_the_selection() {
    let [inside, outside] = shown(DOC, [INSIDE, OUTSIDE], |stage, _, parts| {
        select(stage, parts, (50, 50), (150, 150));
        ctrl_shift(stage, Key::I);
    });
    assert_eq!((inside, outside), (BLACK, WHITE));
}

#[test]
fn a_strip_previews_on_screen_and_ok_applies_what_it_showed() {
    let slide = |then: Option<Key>, steps: usize| {
        shown(DOC, [INSIDE], move |stage, observer, parts| {
            open_and_slide(stage, parts, Command::BrightnessContrast, 0.2);
            assert_eq!(history(observer), (0, 0), "a preview is no step");
            assert!(!observer.borrow().dirty);
            if let Some(key) = then {
                press(stage, key);
            }
            assert_eq!(history(observer), (steps, steps));
        })
    };
    let [preview] = slide(None, 0);
    assert!(preview[0] < 245, "the preview darkened it: {preview:?}");
    let [cancelled] = slide(Some(Key::ESCAPE), 0);
    assert_eq!(cancelled, WHITE, "Cancel drops the preview");
    let [applied] = slide(Some(Key::RETURN), 1);
    assert!(near(preview, applied, 1), "{preview:?} vs {applied:?}");
}

#[test]
fn hue_saturation_previews_through_the_selection_and_applies_on_ok() {
    let slide = |ok: bool| {
        shown(DOC, [INSIDE, OUTSIDE], move |stage, observer, parts| {
            fill(stage, parts, RED);
            select(stage, parts, (50, 50), (150, 150));
            let before = history(observer).0;
            open_and_slide(stage, parts, Command::HueSaturation, 0.75);
            assert_eq!(history(observer).0, before, "the preview is no step");
            if ok {
                press(stage, Key::RETURN);
                assert_eq!(history(observer).0, before + 1, "OK is one step");
            }
        })
    };
    let [preview, outside] = slide(false);
    assert!(!near(preview, RED, 20), "turned: {preview:?}");
    assert_eq!(outside, RED);
    let [applied, outside] = slide(true);
    assert!(near(applied, preview, 2), "{preview:?} vs {applied:?}");
    assert_eq!(outside, RED);
}

#[test]
fn the_preview_changes_only_the_active_layer() {
    let [below] = shown(DOC, [INSIDE], |stage, _, parts| {
        fill(stage, parts, RED);
        // The new, empty layer is the active one: OK would change nothing.
        stage.emit(Msg::Command(Command::AddLayer));
        open_and_slide(stage, parts, Command::HueSaturation, 0.75);
    });
    assert_eq!(below, RED);
}

#[test]
fn a_neutral_strip_applies_nothing_and_an_open_one_keeps_everything_out() {
    session(|stage, observer, parts| {
        stage.emit(Msg::Command(Command::HueSaturation));
        ctrl_shift(stage, Key::I);
        let at = |x, y| parts.areas.canvas_at(x, y);
        drag(stage, at(10, 10), at(60, 60), MouseButton::Left);
        assert_eq!(history(observer), (0, 0), "no key or pointer got past it");
        press(stage, Key::RETURN);
        assert_eq!(history(observer), (0, 0), "no pixel changed, no step");
    });
}

#[test]
fn resize_scales_by_the_percentage_typed_as_one_step() {
    session(|stage, observer, _| {
        let size = || status(observer, 1);
        // The percentage field has the keyboard.
        ctrl(stage, Key::R);
        replace_text(stage, "50");
        press(stage, Key::RETURN);
        assert_eq!(size(), "160 x 120");
        assert_eq!(status(observer, 3), "Resized to 160 x 120");
        assert_eq!(history(observer), (1, 1), "one step");
        ctrl(stage, Key::Z);
        assert_eq!(size(), "320 x 240");

        ctrl(stage, Key::R);
        replace_text(stage, "10");
        press(stage, Key::ESCAPE);
        assert_eq!(size(), "320 x 240", "Esc cancels");
        // Reopened, the fields start over from the current size.
        ctrl(stage, Key::R);
        press(stage, Key::RETURN);
        assert_eq!(size(), "320 x 240");
    });
}

#[test]
fn resize_refuses_bad_input_and_keeps_the_dialog_open() {
    session(|stage, observer, parts| {
        ctrl(stage, Key::R);
        for bad in ["0", "abc", "-5", "", "100000"] {
            replace_text(stage, bad);
            press(stage, Key::RETURN);
            let message = status(observer, 3);
            assert!(message.starts_with("Resize failed"), "{bad:?}: {message}");
            assert_eq!(status(observer, 1), "320 x 240", "{bad:?}");
            assert!(!stage.ui().is_visible(parts.canvas), "{bad:?} closed it");
        }
        assert_eq!(history(observer), (0, 0));
    });
}

/// Fills the picture red and makes the canvas 400 wide with the picture at
/// `anchor`; the colours near the new left and right edges.
fn widened(anchor: Anchor) -> [[u8; 4]; 2] {
    let picks = [(10, 120), (390, 120)];
    shown((400, 240), picks, move |stage, observer, parts| {
        fill(stage, parts, RED);
        // Ctrl+Shift+R; the width field has the keyboard.
        ctrl_shift(stage, Key::R);
        replace_text(stage, "400");
        stage.emit(Msg::CanvasSize(CanvasSizeMsg::Anchor(anchor)));
        press(stage, Key::RETURN);
        assert_eq!(status(observer, 1), "400 x 240");
        assert_eq!(history(observer).0, 2, "the fill and one more step");
    })
}

#[test]
fn canvas_size_anchors_the_picture_at_the_chosen_cell() {
    let [left, right] = widened(Anchor::ALL[0]);
    assert!(near(left, RED, 0) && !near(right, RED, 100), "top left");
    let [left, right] = widened(Anchor::ALL[8]);
    assert!(!near(left, RED, 100) && near(right, RED, 0), "bottom right");
}

#[test]
fn canvas_size_refuses_bad_sides_and_cancels_cleanly() {
    session(|stage, observer, parts| {
        ctrl_shift(stage, Key::R);
        for bad in ["", "x", "0", "99999"] {
            replace_text(stage, bad);
            press(stage, Key::RETURN);
            let message = status(observer, 3);
            assert!(message.starts_with("Canvas Size failed"), "{message}");
            assert_eq!(status(observer, 1), "320 x 240", "{bad:?}");
        }
        press(stage, Key::ESCAPE);
        assert!(stage.ui().is_visible(parts.canvas), "Esc closed it");
        assert_eq!(history(observer), (0, 0));
    });
}
