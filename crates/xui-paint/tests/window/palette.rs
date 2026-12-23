//! The palette one paints with, and the colours of the finished picture.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::message::{Key, MouseButton};
use xui_paint::machine::{AsDrawn, FinalColors, Machine};
use xui_paint::model::{Bitmap, Swatches, Tool};
use xui_paint::view::{Command, PalettesMsg, Setup};
use xui_paint::{Msg, PaletteStore};

use super::driver::*;

/// Palettes kept in memory. One called `bad` cannot be read.
#[derive(Default)]
struct Shelf(RefCell<Vec<(String, Swatches)>>);

impl PaletteStore for Shelf {
    fn list(&self) -> Vec<String> {
        self.0
            .borrow()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn load(&self, name: &str) -> Result<Swatches, String> {
        let shelf = self.0.borrow();
        let found = shelf.iter().find(|(listed, _)| listed == name);
        let found = found.filter(|_| name != "bad");
        found
            .map(|(_, swatches)| swatches.clone())
            .ok_or_else(|| format!("no {name}"))
    }

    fn saved_name(&self, name: &str) -> String {
        name.to_lowercase()
    }

    fn save(&self, name: &str, swatches: &Swatches) -> Result<(), String> {
        let name = self.saved_name(name);
        let mut shelf = self.0.borrow_mut();
        shelf.retain(|(listed, _)| *listed != name);
        shelf.push((name, swatches.clone()));
        Ok(())
    }
}

/// A machine that shows no blue and has room for two colours.
struct NoBlue;

impl Machine for NoBlue {
    fn name(&self) -> String {
        "No blue".to_string()
    }

    fn finish(&self, picture: &Bitmap) -> FinalColors {
        let mut colors = AsDrawn.finish(picture);
        for color in &mut colors.colors {
            color.shown[2] = 0;
        }
        colors.limit = Some(2);
        if colors.count > 2 {
            colors.palettes.clear();
            colors.problem = Some("only two colours fit".to_string());
        }
        colors
    }
}

fn setup() -> Setup {
    Setup::new(Rc::new(OnePicture::default()))
}

/// The part of the finished colours' panel `index` cells into its first row,
/// under the palette's four rows.
fn finished_cell(areas: &Areas, index: i32, row: i32) -> (i32, i32) {
    let (x, y) = swatch(areas, 24 + index);
    // To the next row, past the paddings, the gap and the line of text.
    (x, y + 18 + 8 + 4 + 20 + row * 18 - 9 + 9)
}

fn double_click(stage: &Stg<'_>, at: (i32, i32)) {
    click(stage, at, MouseButton::Left);
    stage.inject(xui_core::backend::Event::MouseDoubleClick {
        x: at.0,
        y: at.1,
        button: MouseButton::Left,
        modifiers: xui_core::message::Modifiers::NONE,
    });
    stage.inject(up(at.0, at.1, MouseButton::Left));
}

#[test]
fn the_palette_can_be_changed() {
    let image = session(|stage, observer, parts| {
        let areas = &parts.areas;
        // Ctrl+click takes black out, so the next colour moves up.
        stage.inject(down_with(swatch(areas, 0), MouseButton::Left, CTRL));
        click(stage, swatch(areas, 0), MouseButton::Left);
        assert_eq!(observer.borrow().primary, [128, 128, 128, 255]);
        stage.emit(Msg::ResetColors);
        stage.emit(Msg::AddSwatch);
        assert_eq!(status(observer, 3), "Added #000000 to the palette");
        stage.emit(Msg::AddSwatch);
        assert_eq!(status(observer, 3), "#000000 is in the palette already");
        click(stage, swatch(areas, 31), MouseButton::Left);
        assert_eq!(observer.borrow().primary, BLACK, "added at the end");
        // A double click edits a colour; Cancel brings it back.
        double_click(stage, swatch(areas, 2));
        assert_eq!(observer.borrow().editing, None, "it is not a side");
        stage.emit(Msg::ColorEditing([1, 2, 3, 255]));
        stage.emit(Msg::ColorCancel);
        click(stage, swatch(areas, 2), MouseButton::Left);
        assert_eq!(observer.borrow().primary, RED);
        double_click(stage, swatch(areas, 2));
        stage.emit(Msg::ColorEditing([1, 2, 3, 255]));
        stage.emit(Msg::ColorDone);
        click(stage, swatch(areas, 2), MouseButton::Left);
        assert_eq!(observer.borrow().primary, [1, 2, 3, 255]);
        assert!(!observer.borrow().dirty, "the palette is not the picture");
        double_click(stage, swatch(areas, 2));
    });
    keep(&image, "paint-edit-swatch.png");
}

#[test]
fn a_colour_of_the_picture_changes_everywhere() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        stage.emit(Msg::Tool(Tool::Rectangle));
        let (x, y) = areas.canvas_at(20, 20);
        click(stage, swatch(areas, 3), MouseButton::Left);
        drag(stage, (x, y), (x + 50, y + 50), MouseButton::Left);
        // White is the first colour of the picture and red the second.
        let red = finished_cell(areas, 1, 0);
        move_to(stage, red);
        assert_eq!(
            status(observer, 3),
            "#FF0000: double-click to change it everywhere"
        );
        double_click(stage, red);
        stage.emit(Msg::ColorEditing(BLUE));
        stage.emit(Msg::ColorDone);
        move_to(stage, areas.canvas_at(150, 150));
        assert_eq!(status(observer, 3), "Changed to #0000FF everywhere");
        click(stage, red, MouseButton::Left);
        assert_eq!(observer.borrow().primary, BLUE);
        ctrl(stage, Key::Z);
        click(stage, red, MouseButton::Left);
        assert_eq!(observer.borrow().primary, RED, "one step to undo");
        // Kept as it was, it is no edit.
        let steps = observer.borrow().history;
        double_click(stage, red);
        stage.emit(Msg::ColorDone);
        assert_eq!(observer.borrow().history, steps);
    });
}

#[test]
fn the_picture_can_take_the_palettes_colours_and_the_other_way() {
    session(|stage, observer, parts| {
        let areas = &parts.areas;
        // Paint with a colour that is not in the palette.
        double_click(stage, primary_swatch(areas));
        stage.emit(Msg::ColorEditing([250, 10, 10, 255]));
        stage.emit(Msg::ColorDone);
        click(stage, areas.canvas_at(20, 20), MouseButton::Left);
        stage.emit(Msg::Command(Command::PaletteFromPicture));
        assert_eq!(status(observer, 3), "The palette has the picture's colours");
        click(stage, swatch(areas, 1), MouseButton::Left);
        assert_eq!(observer.borrow().primary, [250, 10, 10, 255]);
        stage.emit(Msg::Command(Command::MatchPalette));
        assert_eq!(
            status(observer, 3),
            "The picture has only colours of the palette"
        );
        stage.emit(Msg::Command(Command::DefaultPalette));
        stage.emit(Msg::Command(Command::MatchPalette));
        assert_eq!(status(observer, 3), "Matched the picture to the palette");
        stage.emit(Msg::Command(Command::PaletteFromPicture));
        click(stage, swatch(areas, 1), MouseButton::Left);
        assert_eq!(observer.borrow().primary, RED);
    });
}

#[test]
fn palettes_are_saved_and_loaded_by_name() {
    let shelf = Rc::new(Shelf::default());
    let bad = Swatches::default();
    shelf.0.borrow_mut().push(("bad".to_string(), bad));
    let kept = Rc::clone(&shelf);
    let setup = setup().with_palettes(shelf);
    let image = session_of(
        setup,
        |_| {},
        move |stage, observer, parts| {
            let areas = &parts.areas;
            stage.inject(down_with(swatch(areas, 0), MouseButton::Left, CTRL));
            stage.emit(Msg::Command(Command::Palettes));
            // Tool letters belong to the name.
            type_text(stage, "Forest");
            press(stage, Key::RETURN);
            assert_eq!(status(observer, 3), "Saved forest");
            assert_eq!(kept.list(), ["bad", "forest"]);
            stage.emit(Msg::Command(Command::DefaultPalette));

            // Saving under a name that is taken asks once.
            stage.emit(Msg::Command(Command::Palettes));
            type_text(stage, "Forest");
            stage.emit(Msg::Palettes(PalettesMsg::Save));
            assert_eq!(kept.load("forest").unwrap().colors().len(), 31);
            stage.emit(Msg::Palettes(PalettesMsg::Save));
            assert_eq!(kept.load("forest").unwrap(), Swatches::default());

            stage.emit(Msg::Command(Command::Palettes));
            stage.emit(Msg::Palettes(PalettesMsg::Picked(0)));
            stage.emit(Msg::Palettes(PalettesMsg::Load));
            stage.emit(Msg::Tool(Tool::Brush));
            assert_eq!(observer.borrow().tool, Tool::Pencil, "still open");
            press(stage, Key::ESCAPE);
            stage.emit(Msg::Tool(Tool::Brush));
            assert_eq!(observer.borrow().tool, Tool::Brush, "closed");
            stage.emit(Msg::Command(Command::Palettes));
            stage.emit(Msg::Palettes(PalettesMsg::Picked(0)));
            stage.emit(Msg::Palettes(PalettesMsg::Load));
        },
    );
    keep(&image, "paint-palettes.png");
}

#[test]
fn a_host_without_a_shelf_offers_no_saved_palettes() {
    session(|stage, observer, parts| {
        let row = xui_paint::view::menu_item(Msg::Command(Command::Palettes)).unwrap();
        assert!(!parts.menu.is_enabled(row));
        stage.emit(Msg::Command(Command::Palettes));
        assert_eq!(status(observer, 3), "Palettes cannot be saved here");
    });
}

#[test]
fn the_finished_colours_are_those_of_the_chosen_machine() {
    let setup = setup().with_machines(vec![Rc::new(AsDrawn), Rc::new(NoBlue)]);
    let image = session_of(
        setup,
        |_| {},
        |stage, observer, parts| {
            let areas = &parts.areas;
            for (index, color) in [3, 10].into_iter().enumerate() {
                click(stage, swatch(areas, color), MouseButton::Left);
                let at = areas.canvas_at(20 + index as i32 * 9, 20);
                click(stage, at, MouseButton::Left);
            }
            stage.emit(Msg::Machine(1));
            // Under the choice of the machine.
            let (x, y) = finished_cell(areas, 0, 0);
            move_to(stage, (x, y + 26 + 2 - 20));
            assert_eq!(status(observer, 3), "only two colours fit");
        },
    );
    keep(&image, "paint-machine.png");
}
