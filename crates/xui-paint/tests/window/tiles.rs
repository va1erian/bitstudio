//! View > Tile Grid and View > Tile Layout.

use std::cell::Cell;
use std::rc::Rc;

use xui_core::message::MouseButton;
use xui_paint::Msg;
use xui_paint::model::Tool;
use xui_paint::view::{Command, TilesMsg};

use super::driver::*;

/// Where the Tile Layout panel's drawing starts, from the top of the panel's
/// left edge: past the frame, its title and the buttons.
const LAYOUT: (i32, i32) = (17, 63);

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

#[test]
fn the_layout_follows_the_picture_and_takes_tiles() {
    let origin = Rc::new(Cell::new((0, 0)));
    let placed = Rc::clone(&origin);
    let image = session(move |stage, observer, parts| {
        // A red dot in the first tile, which stays the one to put down.
        click(stage, swatch(&parts.areas, 3), MouseButton::Left);
        click(stage, parts.areas.canvas_at(1, 1), MouseButton::Left);
        stage.emit(Msg::Command(Command::TileLayout));
        assert!(is_checked(parts, Command::TileLayout));
        let canvas = stage.ui().bounds(parts.canvas);
        assert!(canvas.right < parts.areas.canvas.right, "it makes room");
        let at = |x, y| (canvas.right + LAYOUT.0 + x, canvas.top + LAYOUT.1 + y);
        placed.set(at(0, 0));
        stage.emit(Msg::Tiles(TilesMsg::Clear));
        // Two screen pixels to one, so 16 to a tile: cells 2 to 4 of the
        // second row, less the middle one.
        drag(stage, at(40, 24), at(72, 24), MouseButton::Left);
        click(stage, at(56, 24), MouseButton::Left);
        click(stage, at(56, 24), MouseButton::Right);
        // Drawn after its tile was put down.
        click(stage, swatch(&parts.areas, 10), MouseButton::Left);
        let left = canvas.left + (canvas.width() - 320) / 2;
        let top = canvas.top + (canvas.height() - 240) / 2;
        click(stage, (left + 5, top + 5), MouseButton::Left);
        assert_eq!(observer.borrow().cursor, Some((5, 5)));
    });
    keep(&image, "paint-tile-layout.png");
    let (left, top) = origin.get();
    let shows = |x: i32, y: i32, color| is(&image, (left + x) as u32, (top + y) as u32, color);
    for cell in [2, 4] {
        assert!(shows(cell * 16 + 2, 18, RED), "cell {cell}");
        assert!(shows(cell * 16 + 10, 26, BLUE), "cell {cell} is live");
        assert!(shows(cell * 16 + 14, 18, WHITE), "cell {cell}");
    }
    assert!(!shows(3 * 16 + 2, 18, RED), "taken away");
    assert!(!shows(16 + 14, 18, WHITE), "never put down");
}

#[test]
fn the_layout_repeats_the_selection() {
    let image = session(|stage, _, parts| {
        click(stage, swatch(&parts.areas, 3), MouseButton::Left);
        stage.emit(Msg::Tool(Tool::Fill));
        click(stage, parts.areas.canvas_at(1, 1), MouseButton::Left);
        stage.emit(Msg::Command(Command::SelectAll));
        stage.emit(Msg::Command(Command::TileLayout));
        // The panel keeps its layout while it is closed.
        stage.emit(Msg::Tiles(TilesMsg::Clear));
        stage.emit(Msg::Command(Command::TileLayout));
        stage.emit(Msg::Command(Command::TileLayout));
        stage.emit(Msg::Tiles(TilesMsg::Repeat));
        stage.emit(Msg::Tiles(TilesMsg::ZoomOut));
    });
    keep(&image, "paint-tile-layout-repeat.png");
    assert!(is(&image, 540, 300, RED));
}
