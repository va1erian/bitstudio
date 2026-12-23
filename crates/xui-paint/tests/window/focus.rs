//! Who has the keyboard, what counts as an unsaved change, and what Enter, Esc
//! and the close button do while something is open.

use xui_core::message::{Key, MouseButton};
use xui_core::widget::TaskDialogAction;
use xui_paint::Msg;
use xui_paint::model::{Side, Tool};
use xui_paint::view::Command;

use super::driver::*;

/// Clicks the first number field of the options bar, which sits above the
/// canvas after the 140 px tool name and the field's caption.
fn field_takes_keyboard(stage: &Stg<'_>, parts: &Parts) {
    click(stage, (220, parts.areas.canvas.top - 18), MouseButton::Left);
}

fn canvas_takes_keyboard(stage: &Stg<'_>, parts: &Parts) {
    stage.ui().focus(parts.canvas);
}

/// Whether a frame has taken the canvas's place.
fn frame_open(stage: &Stg<'_>, parts: &Parts) -> bool {
    !stage.ui().is_visible(parts.canvas)
}

#[test]
fn plain_keys_are_left_to_a_field_that_has_the_keyboard() {
    session(|stage, observer, parts| {
        stage.emit(Msg::Tool(Tool::Brush));
        ctrl(stage, Key::A);
        let before = observer.borrow().history;
        field_takes_keyboard(stage, parts);
        for key in [Key::BACK, Key::DELETE, Key::E, Key::P] {
            press(stage, key);
        }
        assert_eq!(observer.borrow().history, before, "no command ran");
        assert_eq!(observer.borrow().tool, Tool::Brush, "no tool switch");
        // A Ctrl chord still works with the field focused.
        ctrl(stage, Key::D);
        assert!(observer.borrow().selection.is_none());
        canvas_takes_keyboard(stage, parts);
        press(stage, Key::E);
        assert_eq!(observer.borrow().tool, Tool::Eraser);
    });
}

#[test]
fn arrows_do_not_nudge_a_float_while_a_field_has_the_keyboard() {
    session(|stage, observer, parts| {
        stage.emit(Msg::Tool(Tool::Brush));
        field_takes_keyboard(stage, parts);
        stage.emit(Msg::Tool(Tool::MovePixels));
        ctrl(stage, Key::A);
        let at = observer.borrow().selection;
        press(stage, Key::RIGHT);
        assert_eq!(observer.borrow().selection, at, "it stayed in the field");
        canvas_takes_keyboard(stage, parts);
        press(stage, Key::RIGHT);
        assert_ne!(observer.borrow().selection, at, "it nudges on the canvas");
    });
}

#[test]
fn paste_into_new_image_asks_before_replacing_unsaved_changes() {
    session(|stage, observer, _| {
        ctrl(stage, Key::A);
        ctrl(stage, Key::C);
        stage.emit(Msg::Command(Command::EraseSelection));
        let edited = observer.borrow().history;
        stage.emit(Msg::Command(Command::PasteNewImage));
        assert_eq!(observer.borrow().history, edited, "waiting");
        stage.emit(Msg::Unsaved(TaskDialogAction::Cancel));
        assert_eq!(observer.borrow().history, edited, "Cancel kept it");
        stage.emit(Msg::Command(Command::PasteNewImage));
        dont_save(stage);
        assert_eq!(observer.borrow().history, (0, 0), "Don't Save replaced it");
    });
}

#[test]
fn esc_during_a_move_selection_drag_takes_the_drag_back() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        stage.emit(Msg::Tool(Tool::RectSelect));
        let (from, to) = (areas.canvas_at(50, 50), areas.canvas_at(100, 100));
        drag(stage, from, to, MouseButton::Left);
        let selected = observer.borrow().selection;
        let steps = observer.borrow().history.0;
        stage.emit(Msg::Tool(Tool::MoveSelection));
        let (x, y) = areas.canvas_at(70, 70);
        stage.inject(down(x, y, MouseButton::Left));
        move_to(stage, (x + 40, y));
        assert_ne!(observer.borrow().selection, selected, "it moved");
        press(stage, Key::ESCAPE);
        assert_eq!(observer.borrow().selection, selected, "Esc put it back");
        assert_eq!(observer.borrow().history.0, steps, "and left no step");
        stage.inject(up(x + 40, y, MouseButton::Left));
        assert_eq!(observer.borrow().selection, selected, "nor the release");
    });
}

#[test]
fn selections_layer_clicks_and_cancelled_properties_are_not_unsaved_edits() {
    session(|stage, observer, _| {
        let unsaved = || observer.borrow().dirty;
        stage.emit(Msg::Command(Command::AddLayer));
        stage.emit(Msg::Save);
        assert!(!unsaved(), "saved");
        stage.emit(Msg::LayerSelect(0));
        stage.emit(Msg::LayerSelect(1));
        assert!(!unsaved(), "a layer click is no edit");
        stage.emit(Msg::LayerProps(0));
        stage.emit(Msg::PropsChanged);
        stage.emit(Msg::PropsCancel);
        assert!(!unsaved(), "a cancelled Properties is none either");
        // A selection is a history step (as in Paint.NET), so it counts, but
        // restoring the saved selection is clean again.
        ctrl(stage, Key::A);
        assert!(unsaved(), "Select All changes the picture's state");
        ctrl(stage, Key::D);
        assert!(!unsaved(), "Deselect is back where the file is");
        // Undo to the saved state is clean; a real edit is not.
        ctrl(stage, Key::A);
        ctrl(stage, Key::Z);
        assert!(!unsaved());
        stage.emit(Msg::Command(Command::InvertColors));
        assert!(unsaved());
        ctrl(stage, Key::Z);
        assert!(!unsaved(), "undo returns to the saved entry");
        ctrl(stage, Key::Y);
        assert!(unsaved());
    });
}

#[test]
fn a_new_edit_after_undo_is_not_the_saved_state() {
    session(|stage, observer, _| {
        stage.emit(Msg::Command(Command::InvertColors));
        stage.emit(Msg::Save);
        assert!(!observer.borrow().dirty);
        ctrl(stage, Key::Z);
        assert!(observer.borrow().dirty);
        // Another edit with the same history length as the saved one.
        stage.emit(Msg::Command(Command::Sepia));
        assert!(observer.borrow().dirty, "a different entry at that depth");
    });
}

#[test]
fn frames_answer_enter_and_esc_and_the_close_button_cancels_them() {
    session(|stage, observer, parts| {
        for key in [Key::ESCAPE, Key::RETURN] {
            ctrl(stage, Key::R);
            assert!(frame_open(stage, parts), "Resize opened");
            press(stage, key);
            assert!(!frame_open(stage, parts), "{key:?} closed it");
        }

        // The colour editor: Esc restores the colour, Enter keeps it.
        for (key, kept) in [(Key::ESCAPE, BLACK), (Key::RETURN, [1, 2, 3, 255])] {
            stage.emit(Msg::EditColor(Side::Primary));
            stage.emit(Msg::ColorEditing([1, 2, 3, 255]));
            press(stage, key);
            assert_eq!(observer.borrow().primary, kept, "{key:?}");
            assert!(observer.borrow().editing.is_none());
        }

        // The close button with a frame open and unsaved changes: the frame
        // is cancelled and the Save question follows.
        stage.emit(Msg::Command(Command::InvertColors));
        ctrl(stage, Key::R);
        stage.emit(Msg::Quit);
        assert!(!frame_open(stage, parts), "the frame was cancelled");
        assert!(observer.borrow().dirty, "the picture is still here, asking");
    });
}

#[test]
fn a_live_lasso_is_drawn_over_the_picture() {
    let frame = |draw: bool| {
        session(move |stage, _, parts| {
            stage.emit(Msg::Tool(Tool::Lasso));
            if draw {
                let at = |x, y| parts.areas.canvas_at(x, y);
                let (x, y) = at(60, 60);
                stage.inject(down(x, y, MouseButton::Left));
                for to in [at(160, 70), at(200, 150), at(90, 170)] {
                    move_to(stage, to);
                }
            }
        })
    };
    let (bare, drawn) = (frame(false), frame(true));
    let differing = (0..bare.height())
        .flat_map(|y| (0..bare.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| bare.pixel(x, y) != drawn.pixel(x, y))
        .count();
    assert!(differing > 200, "only {differing} pixels show the lasso");
}
