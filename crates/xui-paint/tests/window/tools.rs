//! The tools: mouse drags and key presses on the canvas, the tool options, Zoom
//! and Pan, the Color Picker, and Esc mid-drag.

use xui_core::image::Image;
use xui_core::message::{Key, MouseButton};
use xui_paint::Msg;
use xui_paint::model::Tool;
use xui_paint::view::OptMsg;

use super::driver::*;

fn ink(image: &Image, rect: (i32, i32, i32, i32)) -> usize {
    let (l, t, r, b) = rect;
    (t..b)
        .flat_map(|y| (l..r).map(move |x| (x, y)))
        .filter(|&(x, y)| !is(image, x as u32, y as u32, WHITE))
        .count()
}

#[test]
fn esc_during_a_drag_takes_the_stroke_back() {
    let image = session(|stage, observer, parts| {
        let areas = &parts.areas;
        stage.emit(Msg::Tool(Tool::Brush));
        stage.emit(Msg::Size(12));
        let (x, y) = areas.canvas_at(100, 100);
        stage.inject(down(x, y, MouseButton::Left));
        move_to(stage, (x + 60, y));
        assert!(observer.borrow().dragging);
        press(stage, Key::ESCAPE);
        assert!(!observer.borrow().dragging, "Esc ended the drag");
        assert!(!observer.borrow().can_undo, "and recorded nothing");
        // The button comes up later; it must not paint or commit anything.
        stage.inject(up(x + 60, y, MouseButton::Left));
        assert!(!observer.borrow().can_undo);
        // A fresh stroke works afterwards.
        drag(stage, (x, y + 30), (x + 40, y + 30), MouseButton::Left);
        assert!(observer.borrow().can_undo);
    });
    let (x, y) = session_areas().canvas_at(130, 100);
    assert!(
        is(&image, x as u32, y as u32, WHITE),
        "the stroke was taken back"
    );
    let (x, y) = session_areas().canvas_at(120, 130);
    assert!(
        is(&image, x as u32, y as u32, BLACK),
        "the next one painted"
    );
}

#[test]
fn shift_snaps_a_line_to_fifteen_degrees_as_it_is_dragged() {
    let image = session(|stage, observer, parts| {
        let areas = &parts.areas;
        stage.emit(Msg::Tool(Tool::Line));
        stage.emit(Msg::Size(3));
        let (x, y) = areas.canvas_at(60, 60);
        drag_with(stage, (x, y), (x + 100, y + 6), MouseButton::Left, SHIFT);
        assert!(observer.borrow().can_undo);
    });
    let areas = session_areas();
    let (x, y) = areas.canvas_at(150, 60);
    assert!(is(&image, x as u32, y as u32, BLACK), "the line is level");
    let (x, y) = areas.canvas_at(150, 65);
    assert!(
        is(&image, x as u32, y as u32, WHITE),
        "it ignored the 3 degrees"
    );
}

#[test]
fn every_shape_and_fill_tool_is_one_undo_step_from_the_window() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        for tool in [
            Tool::Pencil,
            Tool::Brush,
            Tool::Eraser,
            Tool::Line,
            Tool::Rectangle,
            Tool::RoundedRectangle,
            Tool::Ellipse,
            Tool::Gradient,
            Tool::Fill,
        ] {
            stage.emit(Msg::Tool(tool));
            let before = observer.borrow().history;
            let (x, y) = areas.canvas_at(60, 60);
            stage.inject(down(x, y, MouseButton::Left));
            for step in 1..=4 {
                move_to(stage, (x + step * 20, y + step * 15));
            }
            stage.inject(up(x + 80, y + 60, MouseButton::Left));
            let after = observer.borrow().history;
            assert_eq!(after.0, before.0 + 1, "{tool:?}: one step");
            ctrl(stage, Key::Z);
            assert_eq!(observer.borrow().history.0, before.0, "{tool:?}: undone");
            ctrl(stage, Key::Y);
            ctrl(stage, Key::Z);
        }
    });
}

#[test]
fn the_pencil_with_shift_draws_from_the_last_point() {
    let image = session(|stage, _, parts| {
        let areas = &parts.areas;
        let (x, y) = areas.canvas_at(40, 40);
        stage.inject(down(x, y, MouseButton::Left));
        stage.inject(up(x, y, MouseButton::Left));
        stage.inject(down_with((x + 50, y), MouseButton::Left, SHIFT));
        stage.inject(up_with((x + 50, y), MouseButton::Left, SHIFT));
    });
    let (x, y) = session_areas().canvas_at(65, 40);
    assert!(is(&image, x as u32, y as u32, BLACK), "joined by a line");
}

#[test]
fn the_zoom_tool_zooms_in_out_and_to_a_rectangle() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        press(stage, Key::Z);
        assert_eq!(observer.borrow().tool, Tool::Zoom);
        let (x, y) = areas.canvas_at(160, 120);
        click(stage, (x, y), MouseButton::Left);
        assert_eq!(observer.borrow().zoom_percent, 200, "a click zooms in");
        assert!(!observer.borrow().can_undo, "and is not an edit");
        let (x, y) = (areas.canvas.left + 200, areas.canvas.top + 100);
        click(stage, (x, y), MouseButton::Right);
        assert_eq!(
            observer.borrow().zoom_percent,
            100,
            "a right click zooms out"
        );
        // Dragging a small rectangle fills the view with it.
        let (x, y) = areas.canvas_at(100, 80);
        drag(stage, (x, y), (x + 40, y + 30), MouseButton::Left);
        let zoom = observer.borrow().zoom_percent;
        assert!(zoom >= 800, "zoomed to the rectangle: {zoom}");
        // Esc during a Zoom drag cancels it.
        press(stage, Key::DIGIT0);
        ctrl(stage, Key::DIGIT0);
        assert_eq!(observer.borrow().zoom_percent, 100);
        let (x, y) = areas.canvas_at(100, 80);
        stage.inject(down(x, y, MouseButton::Left));
        move_to(stage, (x + 40, y + 30));
        press(stage, Key::ESCAPE);
        stage.inject(up(x + 40, y + 30, MouseButton::Left));
        assert_eq!(
            observer.borrow().zoom_percent,
            100,
            "Esc cancelled the zoom"
        );
    });
}

#[test]
fn the_pan_tool_drags_the_view_and_never_paints() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        for _ in 0..3 {
            ctrl(stage, Key::from_code(0xBB)); // Ctrl+=
        }
        assert!(observer.borrow().zoom_percent > 200);
        press(stage, Key::H);
        assert_eq!(observer.borrow().tool, Tool::Pan);
        let before = observer.borrow().view_origin;
        let (x, y) = (areas.canvas.left + 200, areas.canvas.top + 150);
        drag(stage, (x, y), (x - 60, y - 40), MouseButton::Left);
        let after = observer.borrow().view_origin;
        assert_ne!(before, after, "the view moved");
        assert_eq!(after.0 - before.0, 60, "by what the pointer moved");
        assert!(!observer.borrow().can_undo, "nothing was drawn");
    });
}

#[test]
fn the_antialiasing_option_is_bound_to_the_brush() {
    let draw = |on: bool| {
        session(move |stage, _, parts| {
            stage.emit(Msg::Tool(Tool::Brush));
            stage.emit(Msg::Size(13));
            stage.emit(Msg::Opt(OptMsg::Antialias(on)));
            let (x, y) = parts.areas.canvas_at(100, 100);
            drag(stage, (x, y), (x, y), MouseButton::Left);
            // The brush ring under the pointer is antialiased too: put the
            // tool away so only the dab is measured.
            stage.emit(Msg::Tool(Tool::Pan));
        })
    };
    let area = |image: &Image| {
        let (x, y) = session_areas().canvas_at(100, 100);
        let (l, t) = (x - 10, y - 10);
        let mut grey = 0;
        for yy in t..t + 21 {
            for xx in l..l + 21 {
                let p = image.pixel(xx as u32, yy as u32).unwrap();
                if p[0] != 255 && p[0] != 0 {
                    grey += 1;
                }
            }
        }
        grey
    };
    assert!(area(&draw(true)) > 0, "a soft edge");
    assert_eq!(area(&draw(false)), 0, "a hard edge");
}

#[test]
fn the_picker_switch_back_option_returns_to_the_previous_tool() {
    session(|stage, observer, parts| {
        press(stage, Key::B);
        press(stage, Key::K);
        stage.emit(Msg::Opt(OptMsg::PickSwitchBack(true)));
        let (x, y) = parts.areas.canvas_at(10, 10);
        click(stage, (x, y), MouseButton::Left);
        assert_eq!(observer.borrow().tool, Tool::Brush, "back to the brush");
        assert_eq!(observer.borrow().primary, WHITE, "after picking the page");
    });
}

#[test]
fn option_messages_change_what_the_next_shape_looks_like() {
    let image = session(|stage, _, parts| {
        stage.emit(Msg::Tool(Tool::Rectangle));
        stage.emit(Msg::Size(4));
        stage.emit(Msg::Opt(OptMsg::ShapeMode(
            xui_paint::model::tools::FillMode::Both,
        )));
        let (x, y) = parts.areas.canvas_at(60, 60);
        drag(stage, (x, y), (x + 100, y + 80), MouseButton::Left);
    });
    let areas = session_areas();
    let (x, y) = areas.canvas_at(110, 100);
    assert!(
        is(&image, x as u32, y as u32, WHITE),
        "filled with the white secondary"
    );
    let (x, y) = areas.canvas_at(110, 61);
    assert!(is(&image, x as u32, y as u32, BLACK), "outlined in black");
    assert!(ink(&image, (x - 20, y - 2, x + 20, y + 3)) > 20);
}

#[test]
fn the_picker_samples_into_the_clicked_side_and_updates_the_swatch() {
    let image = session(|stage, observer, parts| {
        let areas = &parts.areas;
        let dot = areas.canvas_at(50, 60);
        click(stage, swatch(areas, 3), MouseButton::Left);
        assert_eq!(observer.borrow().primary, RED);
        click(stage, dot, MouseButton::Left);

        press(stage, Key::K);
        assert_eq!(observer.borrow().tool, Tool::Picker);
        // The right button samples the dot into the secondary colour only.
        click(stage, dot, MouseButton::Right);
        assert_eq!(observer.borrow().secondary, RED);
        assert_eq!(observer.borrow().primary, RED);
        // The left button samples the white page into the primary only.
        click(stage, areas.canvas_at(200, 60), MouseButton::Left);
        assert_eq!(observer.borrow().primary, WHITE);
        assert_eq!(observer.borrow().secondary, RED);
        // Outside the picture nothing is sampled.
        stage.emit(Msg::ResetColors);
        click(stage, areas.canvas_at(330, 60), MouseButton::Left);
        assert_eq!(observer.borrow().primary, BLACK);
        click(stage, dot, MouseButton::Right);
        assert_eq!(observer.borrow().history, (1, 1), "picking is not an edit");
    });
    let (x, y) = secondary_swatch(&session_areas());
    assert!(is(&image, x as u32, y as u32, RED), "the swatch follows");
}
