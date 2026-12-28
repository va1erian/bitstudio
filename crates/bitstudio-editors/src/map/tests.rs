use rivet_assets::{Map, Picture};

use super::*;

const E: u16 = Map::EMPTY;

fn editor(width: u16, height: u16) -> Editor {
    Editor::new(Map::new(width, height))
}

fn rows(editor: &Editor) -> Vec<Vec<u16>> {
    let map = editor.document.map();
    map.cells
        .chunks(usize::from(map.width))
        .map(<[u16]>::to_vec)
        .collect()
}

fn drag(editor: &mut Editor, from: Cell, to: Cell) {
    editor.press(from, PointerButton::Primary);
    editor.drag_to(to);
    editor.release();
}

#[test]
fn a_pencil_drag_is_one_step_without_gaps() {
    let mut e = editor(4, 4);
    e.stamp = Stamp::single(7);
    drag(&mut e, (0, 0), (3, 3));
    for i in 0..4 {
        assert_eq!(e.document.get((i, i)), Some(7));
    }
    assert!(e.document.is_dirty());
    e.document.undo();
    assert!(!e.document.is_dirty() && !e.document.can_undo());
    e.document.redo();
    assert_eq!(e.document.get((3, 3)), Some(7));
}

#[test]
fn a_dragged_stamp_tiles_its_pattern() {
    let mut e = editor(6, 2);
    e.stamp = Stamp::new(2, 2, vec![1, 2, 3, 4]).unwrap();
    drag(&mut e, (1, 0), (4, 0));
    assert_eq!(rows(&e), [[E, 1, 2, 1, 2, E], [E, 3, 4, 3, 4, E]]);
}

#[test]
fn rectangles_clip_to_the_map_and_show_while_dragged() {
    let mut e = editor(3, 3);
    e.tool = Tool::Rectangle;
    e.stamp = Stamp::single(5);
    e.press((4, 1), PointerButton::Primary);
    e.drag_to((1, -2));
    assert_eq!(e.selection(), Some(((1, -2), (4, 1))));
    assert!(!e.document.is_dirty(), "nothing until release");
    e.release();
    assert_eq!(rows(&e), [[E, 5, 5], [E, 5, 5], [E, E, E]]);
}

#[test]
fn flood_fill_stays_in_its_region() {
    let mut e = editor(4, 3);
    e.stamp = Stamp::single(9);
    drag(&mut e, (2, 0), (2, 2));
    e.tool = Tool::Fill;
    e.stamp = Stamp::single(1);
    drag(&mut e, (0, 0), (0, 0));
    assert_eq!(rows(&e), [[1, 1, 9, E], [1, 1, 9, E], [1, 1, 9, E]]);
    // Filling with what is already there changes nothing and ends.
    drag(&mut e, (0, 0), (0, 0));
    e.stamp = Stamp::new(2, 1, vec![1, 2]).unwrap();
    drag(&mut e, (0, 0), (0, 0));
    assert_eq!(rows(&e)[0], [1, 2, 9, E]);
    drag(&mut e, (-1, 0), (-1, 0));
}

#[test]
fn a_flood_of_the_largest_map_does_not_overflow() {
    let mut e = editor(256, 256);
    e.tool = Tool::Fill;
    drag(&mut e, (128, 128), (128, 128));
    assert!(e.document.map().cells.iter().all(|&c| c == 0));
}

#[test]
fn the_secondary_button_picks_and_the_eraser_empties() {
    let mut e = editor(3, 1);
    e.stamp = Stamp::single(3);
    drag(&mut e, (1, 0), (1, 0));
    e.press((0, 0), PointerButton::Secondary);
    e.drag_to((1, 0));
    e.release();
    assert_eq!(e.stamp, Stamp::new(2, 1, vec![E, 3]).unwrap());
    assert_eq!(e.tool, Tool::Pencil);
    e.tool = Tool::Eraser;
    drag(&mut e, (1, 0), (1, 0));
    assert_eq!(rows(&e), [[E, E, E]]);
    // Picking wholly outside keeps the stamp.
    let kept = e.stamp.clone();
    e.press((9, 9), PointerButton::Secondary);
    e.release();
    assert_eq!(e.stamp, kept);
}

#[test]
fn resizing_keeps_the_top_left_and_can_be_undone() {
    let mut e = editor(2, 2);
    e.stamp = Stamp::new(2, 2, vec![1, 2, 3, 4]).unwrap();
    drag(&mut e, (0, 0), (0, 0));
    e.document.resize(3, 1);
    assert_eq!(rows(&e), [[1, 2, E]]);
    e.document.undo();
    assert_eq!(rows(&e), [[1, 2], [3, 4]]);
    e.document.redo();
    e.document.resize(0, 999);
    assert_eq!((e.document.map().width, e.document.map().height), (1, 256));
}

#[test]
fn history_is_bounded_and_saving_clears_the_mark() {
    let mut e = editor(1, 1);
    for tile in 0..150 {
        e.stamp = Stamp::single(tile);
        drag(&mut e, (0, 0), (0, 0));
    }
    e.document.mark_saved();
    assert!(!e.document.is_dirty());
    let mut steps = 0;
    while e.document.can_undo() {
        e.document.undo();
        steps += 1;
    }
    assert_eq!(steps, 100);
    assert_eq!(e.document.get((0, 0)), Some(49));
}

#[test]
fn whatever_is_drawn_can_be_written_and_read_back() {
    let mut e = editor(5, 4);
    e.stamp = Stamp::new(2, 1, vec![Map::MAX_CELL, Map::MAX_CELL + 1]).unwrap();
    assert_eq!(e.stamp.tile(1, 0), E, "a map cannot hold that");
    drag(&mut e, (0, 0), (4, 3));
    e.document.set_tiles(Some("gfx/a.png".to_string()));
    let map = e.document.map();
    assert_eq!(Map::parse(&map.to_text()).as_ref(), Ok(map));
}

#[test]
fn zooming_keeps_the_cell_under_the_pointer() {
    let cells = (100, 100);
    let view = (200, 200);
    let mut camera = Camera::new(2, 8, true);
    camera.pan(400, 400, cells, view);
    let under = camera.cell_at(90, 60);
    camera.zoom_to(4, (90, 60), cells, view);
    assert_eq!(camera.cell_at(90, 60), under);
    camera.zoom_to(99, (0, 0), cells, view);
    assert_eq!(camera.zoom(), MAX_ZOOM);
    // Content smaller than the view is centred.
    let mut camera = Camera::new(1, 8, true);
    camera.clamp((5, 5), view);
    assert_eq!(camera.origin(), (-80, -80));
    assert_eq!(camera.cell_at(79, 80), (-1, 0));
}

#[test]
fn a_tile_set_numbers_row_by_row() {
    let picture = |width, height| Picture {
        width,
        height,
        pixels: (0..width * height)
            .map(|i| [(i % 251) as u8, 0, 0, 255])
            .collect(),
    };
    assert!(TileSet::new(picture(7, 8), 8).is_none());
    let set = TileSet::new(picture(20, 16), 8).unwrap();
    assert_eq!((set.columns(), set.rows(), set.count()), (2, 2, 4));
    assert_eq!(set.pixel(3, 0, 0), Some([(8 * 20 + 8) as u8, 0, 0, 255]));
    assert_eq!(set.pixel(4, 0, 0), None);
    assert_eq!(set.pixel(0, 8, 0), None);
}
