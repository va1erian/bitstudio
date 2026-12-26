//! View > Tile Grid and View > Map Preview.

use std::cell::Cell;
use std::rc::Rc;

use xui_core::backend::Event;
use xui_core::image::Image;
use xui_core::message::MouseButton;
use xui_paint::Msg;
use xui_paint::model::Side;
use xui_paint::view::{Command, Grid, PreviewMsg};

use super::driver::*;

/// Where the panel's sheet of tiles starts, from the top right of the canvas.
const SHEET: (i32, i32) = (17, 63);
/// Where its map starts.
const MAP: (i32, i32) = (17, 253);
/// A tile on screen: the panel opens with two screen pixels to one.
const CELL: i32 = 16;

#[test]
fn the_grids_turn_on_and_off_with_a_check_mark() {
    session(|stage, observer, parts| {
        assert!(is_checked(parts, Command::PixelGrid));
        assert!(!is_checked(parts, Command::TileGrid));
        stage.emit(Msg::Command(Command::TileGrid));
        assert!(is_checked(parts, Command::TileGrid));
        assert_eq!(status(observer, 3), "Tile grid on, shown from 200%");
        stage.emit(Msg::Command(Command::TileGrid));
        assert_eq!(status(observer, 3), "Tile grid off");
        assert!(!is_checked(parts, Command::TileGrid));
        assert!(
            !observer.borrow().dirty,
            "a grid is not part of the picture"
        );
    });
}

/// Where the open panel is.
#[derive(Clone, Copy, Default)]
struct Panel {
    left: i32,
    top: i32,
}

impl Panel {
    /// Opens the panel.
    fn open(stage: &Stg<'_>, parts: &Parts) -> Panel {
        stage.emit(Msg::Command(Command::MapPreview));
        let canvas = stage.ui().bounds(parts.canvas);
        Panel {
            left: canvas.right,
            top: canvas.top,
        }
    }

    /// The middle of cell `x`, `y` of the drawing that starts at `from`.
    fn cell(self, from: (i32, i32), x: i32, y: i32) -> (i32, i32) {
        (
            self.left + from.0 + x * CELL + CELL / 2,
            self.top + from.1 + y * CELL + CELL / 2,
        )
    }

    fn sheet(self, x: i32, y: i32) -> (i32, i32) {
        self.cell(SHEET, x, y)
    }

    fn map(self, x: i32, y: i32) -> (i32, i32) {
        self.cell(MAP, x, y)
    }
}

/// Fills the 8x8 tile `x`, `y` of the picture with `color`, by hand on the
/// canvas wherever it is now.
fn paint_tile(stage: &Stg<'_>, parts: &Parts, (x, y): (i32, i32), color: [u8; 4]) {
    let side = Side::Primary;
    stage.emit(Msg::Palette { color, side });
    stage.emit(Msg::Size(1));
    let areas = Areas {
        canvas: stage.ui().bounds(parts.canvas),
    };
    for row in 0..8 {
        let at = |column| areas.canvas_at(x * 8 + column, y * 8 + row);
        drag(stage, at(0), at(7), MouseButton::Left);
    }
}

fn shows(image: &Image, at: (i32, i32), color: [u8; 4]) -> bool {
    is(image, at.0 as u32, at.1 as u32, color)
}

/// Whether window pixel `at` has the checkerboard, not a tile: one of its two
/// greys is next to it.
fn empty(image: &Image, at: (i32, i32)) -> bool {
    let grey = [204, 204, 204, 255];
    shows(image, (at.0 - 4, at.1 - 4), grey) || shows(image, (at.0 + 4, at.1 - 4), grey)
}

/// Runs `step` with the panel open; the pointer is off the panel in the image.
fn with_panel(step: impl FnOnce(&Stg<'_>, &Seen, &Parts, Panel) + 'static) -> (Image, Panel) {
    let slot = Rc::new(Cell::new(Panel::default()));
    let keep = Rc::clone(&slot);
    let image = session(move |stage, observer, parts| {
        let panel = Panel::open(stage, parts);
        keep.set(panel);
        step(stage, observer, parts, panel);
        move_to(stage, (panel.left - 50, panel.top + 50));
    });
    (image, slot.get())
}

#[test]
fn the_panel_opens_beside_the_canvas_with_an_empty_map() {
    let (image, panel) = with_panel(|stage, _, parts, _| {
        assert!(is_checked(parts, Command::MapPreview));
        let canvas = stage.ui().bounds(parts.canvas);
        assert!(canvas.right < parts.areas.canvas.right, "it makes room");
    });
    keep(&image, "paint-map-preview-empty.png");
    assert!(shows(&image, panel.sheet(3, 3), WHITE), "the picture");
    assert!((0..8).all(|x| empty(&image, panel.map(x, x))));
}

#[test]
fn drawing_shows_on_the_map_and_leaves_the_picked_tile_alone() {
    let (image, panel) = with_panel(|stage, observer, parts, panel| {
        paint_tile(stage, parts, (1, 0), RED);
        click(stage, panel.sheet(1, 0), MouseButton::Left);
        // One pointer event from the first cell to the last leaves no gap.
        drag(stage, panel.map(1, 1), panel.map(5, 1), MouseButton::Left);
        click(stage, panel.map(3, 1), MouseButton::Right);
        // Drawing elsewhere picks nothing, and what is drawn on the tile
        // shows in the cells that have it already.
        paint_tile(stage, parts, (2, 0), BLACK);
        paint_tile(stage, parts, (1, 0), BLUE);
        let edits = observer.borrow().history;
        click(stage, panel.map(1, 3), MouseButton::Left);
        assert_eq!(observer.borrow().history, edits, "the map is no edit");
    });
    keep(&image, "paint-map-preview.png");
    for cell in [(1, 1), (2, 1), (4, 1), (5, 1), (1, 3)] {
        assert!(shows(&image, panel.map(cell.0, cell.1), BLUE), "{cell:?}");
    }
    for cell in [(0, 1), (3, 1), (6, 1), (2, 3)] {
        assert!(empty(&image, panel.map(cell.0, cell.1)), "{cell:?}");
    }
}

#[test]
fn the_second_press_of_a_double_click_counts() {
    let (image, panel) = with_panel(|stage, _, parts, panel| {
        paint_tile(stage, parts, (0, 0), RED);
        let (x, y) = panel.map(1, 1);
        click(stage, (x, y), MouseButton::Right);
        stage.inject(Event::MouseDoubleClick {
            x,
            y,
            button: MouseButton::Left,
            modifiers: Default::default(),
        });
        stage.inject(up(x, y, MouseButton::Left));
    });
    assert!(shows(&image, panel.map(1, 1), RED));
}

#[test]
fn several_tiles_go_down_side_by_side() {
    let (image, panel) = with_panel(|stage, _, parts, panel| {
        paint_tile(stage, parts, (0, 0), RED);
        paint_tile(stage, parts, (1, 1), BLUE);
        drag(
            stage,
            panel.sheet(1, 1),
            panel.sheet(0, 0),
            MouseButton::Left,
        );
        drag(stage, panel.map(1, 1), panel.map(4, 1), MouseButton::Left);
    });
    keep(&image, "paint-map-preview-block.png");
    for left in [1, 3] {
        assert!(shows(&image, panel.map(left, 1), RED));
        assert!(shows(&image, panel.map(left + 1, 1), WHITE));
        assert!(shows(&image, panel.map(left + 1, 2), BLUE));
    }
    assert!(empty(&image, panel.map(5, 1)));
}

#[test]
fn the_map_scrolls_zooms_fills_and_clears() {
    let (image, panel) = with_panel(|stage, _, parts, panel| {
        paint_tile(stage, parts, (0, 0), RED);
        stage.emit(Msg::Preview(PreviewMsg::Fill));
        // Closing the panel keeps what is on it.
        stage.emit(Msg::Command(Command::MapPreview));
        stage.emit(Msg::Command(Command::MapPreview));
        click(stage, panel.map(0, 0), MouseButton::Right);
    });
    assert!(empty(&image, panel.map(0, 0)));
    assert!(shows(&image, panel.map(7, 9), RED));

    let (image, panel) = with_panel(|stage, _, parts, panel| {
        paint_tile(stage, parts, (0, 0), RED);
        click(stage, panel.map(2, 2), MouseButton::Left);
        // The middle button and the wheel scroll two tiles each.
        drag(stage, panel.map(4, 4), panel.map(2, 4), MouseButton::Middle);
        let (x, y) = panel.map(4, 4);
        stage.inject(Event::MouseWheel {
            delta: -1,
            horizontal: false,
            x,
            y,
            modifiers: Default::default(),
        });
    });
    assert!(shows(&image, panel.map(0, 0), RED));

    let (image, panel) = with_panel(|stage, _, parts, panel| {
        paint_tile(stage, parts, (1, 0), RED);
        stage.emit(Msg::Preview(PreviewMsg::Fill));
        stage.emit(Msg::Preview(PreviewMsg::Clear));
        let (x, y) = panel.sheet(0, 0);
        stage.inject(Event::MouseWheel {
            delta: 1,
            horizontal: false,
            x,
            y,
            modifiers: CTRL,
        });
    });
    keep(&image, "paint-map-preview-zoom.png");
    assert!(empty(&image, panel.map(3, 3)));
    // Where the third tile was before.
    let (x, y) = panel.sheet(2, 0);
    assert!(shows(&image, (x - 4, y), RED), "24 pixels to a tile");

    let (image, panel) = with_panel(|stage, _, parts, _| {
        paint_tile(stage, parts, (0, 0), RED);
        stage.emit(Msg::Preview(PreviewMsg::Fill));
        for _ in 0..5 {
            stage.emit(Msg::Preview(PreviewMsg::ZoomOut(Grid::Map)));
        }
    });
    keep(&image, "paint-map-preview-whole.png");
    assert!(
        shows(&image, panel.map(6, 6), RED),
        "the map is in the middle"
    );
    assert!(
        !shows(&image, panel.map(0, 0), RED),
        "and all of it in view"
    );
}
