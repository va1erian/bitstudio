//! The Layers panel, Layer Properties, the layer commands, the History jumps
//! and the alpha of a colour.

use xui_core::backend::Event;
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_paint::Msg;
use xui_paint::model::Side;
use xui_paint::view::Command;

use super::driver::*;

/// A row of the Layers panel at the test DPI.
const ROW: i32 = 40;
/// Where the panel starts under the Colors panel and the finished colours of a
/// new picture, which are one row: the canvas and the column share their top.
const PANEL_TOP: i32 = 194;

/// The middle of the panel's row `row`, counted from the top layer.
fn row_at(areas: &Areas, row: i32) -> (i32, i32) {
    (
        areas.canvas.right + 100,
        areas.canvas.top + PANEL_TOP + row * ROW + ROW / 2,
    )
}

/// The eye of the panel's row `row`.
fn eye_at(areas: &Areas, row: i32) -> (i32, i32) {
    (areas.canvas.right + 14, row_at(areas, row).1)
}

fn layers(observer: &Seen) -> Vec<(String, bool, u8)> {
    observer.borrow().layers.clone()
}

fn history(observer: &Seen) -> (usize, usize) {
    observer.borrow().history
}

/// A short stroke at each of `xs`, one history step each.
fn strokes(stage: &Stg<'_>, parts: &Parts, xs: &[i32]) {
    for x in xs {
        let (x, y) = parts.areas.canvas_at(*x, 40);
        drag(stage, (x, y), (x + 10, y), MouseButton::Left);
    }
}

#[test]
fn clicking_a_row_selects_and_the_eye_hides_with_a_named_step() {
    session(|stage, observer, parts| {
        stage.emit(Msg::Command(Command::AddLayer));
        stage.emit(Msg::Command(Command::AddLayer));
        assert_eq!(observer.borrow().active_layer, 2);
        // Rows are top first, so the third row is the bottom layer.
        click(stage, row_at(&parts.areas, 2), MouseButton::Left);
        assert_eq!(observer.borrow().active_layer, 0);
        assert_eq!(history(observer).0, 2, "selecting is not an edit");
        click(stage, eye_at(&parts.areas, 1), MouseButton::Left);
        assert!(!layers(observer)[1].1, "the eye hid the middle layer");
        assert_eq!(observer.borrow().active_layer, 0, "the eye does not select");
        ctrl(stage, Key::Z);
        assert!(layers(observer)[1].1);
        assert_eq!(status(observer, 3), "Undid Hide Layer", "a named step");
    });
}

#[test]
fn a_double_click_on_a_row_opens_that_layers_properties() {
    session(|stage, observer, parts| {
        stage.emit(Msg::Command(Command::AddLayer));
        let (x, y) = row_at(&parts.areas, 1);
        stage.inject(Event::MouseDoubleClick {
            x,
            y,
            button: MouseButton::Left,
            modifiers: Modifiers::NONE,
        });
        assert!(observer.borrow().props_open);
        assert_eq!(observer.borrow().active_layer, 0);
    });
}

#[test]
fn layer_properties_ok_is_one_step_and_cancel_restores() {
    session(|stage, observer, _| {
        stage.emit(Msg::Command(Command::AddLayer));
        press(stage, Key::F4);
        assert!(observer.borrow().props_open);
        // The name field has the keyboard.
        replace_text(stage, "Sky");
        assert_eq!(layers(observer)[1].0, "Sky", "shown live");
        assert_eq!(history(observer).0, 1, "a preview is not a step");
        press(stage, Key::ESCAPE);
        assert!(!observer.borrow().props_open);
        assert_eq!(layers(observer)[1].0, "Layer 2", "Cancel restores");
        assert_eq!(history(observer).0, 1);

        press(stage, Key::F4);
        replace_text(stage, "Sky");
        press(stage, Key::RETURN);
        assert_eq!(history(observer).0, 2, "OK is one step");
        ctrl(stage, Key::Z);
        assert_eq!(layers(observer)[1].0, "Layer 2");
        ctrl(stage, Key::Y);
        assert_eq!(layers(observer)[1].0, "Sky");
    });
}

#[test]
fn every_layer_menu_command_and_key_runs_and_undoes() {
    session(|stage, observer, _| {
        let n = || layers(observer).len();
        ctrl_shift(stage, Key::N);
        assert_eq!(n(), 2);
        ctrl_shift(stage, Key::D);
        assert_eq!(n(), 3);
        stage.emit(Msg::Command(Command::MoveLayerDown));
        assert_eq!(observer.borrow().active_layer, 1);
        stage.emit(Msg::Command(Command::MoveLayerUp));
        assert_eq!(observer.borrow().active_layer, 2);
        ctrl(stage, Key::M);
        assert_eq!(n(), 2);
        stage.emit(Msg::Command(Command::FlipLayerHorizontal));
        stage.emit(Msg::Command(Command::FlipLayerVertical));
        stage.emit(Msg::Command(Command::DeleteLayer));
        assert_eq!(n(), 1);
        let steps = history(observer).0;
        stage.emit(Msg::Command(Command::Rotate90Cw));
        stage.emit(Msg::Command(Command::Rotate90Ccw));
        stage.emit(Msg::Command(Command::Rotate180));
        stage.emit(Msg::Command(Command::FlipHorizontal));
        stage.emit(Msg::Command(Command::FlipVertical));
        assert_eq!(history(observer).0, steps + 5);
        ctrl_shift(stage, Key::N);
        ctrl_shift(stage, Key::N);
        ctrl_shift(stage, Key::F);
        assert_eq!(n(), 1, "Ctrl+Shift+F flattens");
        ctrl(stage, Key::Z);
        assert_eq!(n(), 3, "and undoes");
        // Undo everything back to the one starting layer.
        for _ in 0..history(observer).0 {
            ctrl(stage, Key::Z);
        }
        assert_eq!(history(observer).0, 0);
        assert_eq!(n(), 1);
    });
}

#[test]
fn the_history_jump_goes_both_ways() {
    session(|stage, observer, parts| {
        strokes(stage, parts, &[20, 60, 100]);
        for (step, expected) in [(0, 0), (3, 3), (1, 1), (99, 3)] {
            stage.emit(Msg::HistoryJump(step));
            assert_eq!(history(observer), (expected, 3), "jump to {step}");
        }
    });
}

#[test]
fn the_alpha_of_a_colour_survives_the_panel_and_cancel_restores_it() {
    session(|stage, observer, _| {
        let primary = || observer.borrow().primary;
        stage.emit(Msg::EditColor(Side::Primary));
        stage.emit(Msg::ColorAlpha(128));
        assert_eq!(primary(), [0, 0, 0, 128]);
        stage.emit(Msg::ColorEditing([10, 20, 30, 255]));
        assert_eq!(primary(), [10, 20, 30, 128], "the panel is RGB only");
        stage.emit(Msg::ColorCancel);
        assert_eq!(primary(), BLACK);
        stage.emit(Msg::EditColor(Side::Primary));
        stage.emit(Msg::ColorAlpha(77));
        stage.emit(Msg::ColorDone);
        assert_eq!(primary(), [0, 0, 0, 77]);
    });
}
