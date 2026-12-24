//! The map editor, driven without a real window through injected input.

mod common;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bitstudio_editors::map::Tool;
use bitstudio_editors::{MapFile, MapMsg, MapView, MapWindow, MapWindowMsg, open_map};
use common::{capture, child, level, project, snapshot_path, tile_pixel, with_host, write_picture};
use rivet_assets::Map;
use xui_canvas::snapshot::{Snapshot, SnapshotError, Stage, render_with};
use xui_core::app::{App, Ui};
use xui_core::backend::{BackendError, Event};
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::widget::TaskDialogAction;
use xui_core::{Dip, Theme};

type Window = Rc<RefCell<Option<MapWindow>>>;

/// Lets a test ask the running window where things are.
struct Shared(Window);

impl App for Shared {
    type Msg = MapWindowMsg;

    fn update(&mut self, msg: MapWindowMsg, ui: &mut Ui<MapWindowMsg>) {
        if let Some(window) = self.0.borrow_mut().as_mut() {
            window.update(msg, ui);
        }
    }
}

struct Driver<'a, 'b> {
    stage: &'a Stage<'b, MapWindowMsg>,
    window: Window,
}

impl Driver<'_, '_> {
    fn view<T>(&self, ask: impl FnOnce(&MapView<MapWindowMsg>) -> T) -> T {
        ask(self.window.borrow().as_ref().unwrap().view())
    }

    fn cell(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.cell_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("cell {x},{y} is not on screen"))
    }

    fn tile(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.palette_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("tile {x},{y} is not on screen"))
    }

    fn drag(&self, button: MouseButton, from: (i32, i32), to: (i32, i32)) {
        let modifiers = Modifiers::NONE;
        let (x, y) = from;
        self.stage.inject(Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        });
        let (x, y) = to;
        self.stage.inject(Event::MouseMove { x, y, modifiers });
        self.stage.inject(Event::MouseUp {
            x,
            y,
            button,
            modifiers,
        });
    }

    fn click(&self, at: (i32, i32)) {
        self.drag(MouseButton::Left, at, at);
    }

    fn send(&self, msg: MapMsg) {
        self.stage.emit(MapWindowMsg::View(msg));
    }
}

/// Runs `script` against a window on `maps/level.map` of `root`, returning the
/// paths reported saved.
fn drive(
    root: &Path,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    drive_in(Dip(1100.0), Dip(720.0), root, theme, shot, script)
}

/// Like [`drive`], in a window of this size.
fn drive_in(
    width: Dip,
    height: Dip,
    root: &Path,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    let saves: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    let window: Window = Rc::default();
    let file = MapFile::load(root, root.join("maps/level.map")).unwrap();
    let (report, slot, driven) = (Rc::clone(&saves), Rc::clone(&window), Rc::clone(&window));
    let outcome = render_with(
        Snapshot::new(width, height).theme(theme),
        move |ui| {
            let built = MapWindow::build(ui, file, move |path| {
                report.borrow_mut().push(path.to_path_buf());
            })
            .map_err(|error| BackendError::Other(error.to_string()))?;
            *slot.borrow_mut() = Some(built);
            Ok(Shared(slot))
        },
        move |stage| {
            // A first frame, so that the grids know their sizes.
            stage.ui().capture().unwrap();
            script(&Driver {
                stage,
                window: driven,
            });
        },
    );
    match (outcome, shot) {
        (Ok(image), Some(name)) => image.save_png(snapshot_path(&name)).unwrap(),
        (Ok(_) | Err(SnapshotError::NoFrame), None) => {}
        (outcome, _) => panic!("{outcome:?}"),
    }

    saves.borrow().clone()
}

fn saved_map(root: &Path) -> Map {
    Map::parse(&fs::read_to_string(root.join("maps/level.map")).unwrap()).unwrap()
}

#[test]
fn pencil_palette_stamp_save_and_undo() {
    let scratch = project("pencil");
    let root = scratch.0.clone();
    let saves = drive(&root, Theme::light(), None, |driver| {
        // Tile 2 of the palette, drawn across three empty cells.
        driver.click(driver.tile(2, 0));
        driver.drag(MouseButton::Left, driver.cell(2, 2), driver.cell(4, 2));
        // A 2x2 stamp.
        driver.drag(MouseButton::Left, driver.tile(0, 2), driver.tile(1, 3));
        driver.click(driver.cell(10, 8));
        driver.click(driver.cell(20, 8));
        driver.send(MapMsg::Undo);
        driver.send(MapMsg::Save);
    });
    assert_eq!(saves, [root.join("maps/level.map")]);
    let map = saved_map(&root);
    for x in 2..=4 {
        assert_eq!(map.get(x, 2), Some(2), "{x}");
    }
    assert_eq!(map.get(5, 2), Some(Map::EMPTY));
    let block = [(10, 8), (11, 8), (10, 9), (11, 9)];
    assert_eq!(block.map(|(x, y)| map.get(x, y).unwrap()), [16, 17, 24, 25]);
    assert_eq!(map.get(20, 8), Some(Map::EMPTY), "undone");
    assert_eq!(map.tiles.as_deref(), Some("gfx/tiles.png"));
}

#[test]
fn rectangle_fill_eraser_and_picker() {
    let scratch = project("tools");
    let root = scratch.0.clone();
    drive(&root, Theme::light(), None, |driver| {
        // Right click picks the water under the pointer.
        driver.drag(MouseButton::Right, driver.cell(23, 26), driver.cell(23, 26));
        driver.send(MapMsg::Tool(Tool::Rectangle));
        driver.drag(MouseButton::Left, driver.cell(1, 1), driver.cell(2, 2));
        driver.send(MapMsg::Tool(Tool::Fill));
        // The ground's dirt is one region on each side of the water.
        driver.click(driver.cell(0, 26));
        driver.send(MapMsg::Tool(Tool::Eraser));
        driver.click(driver.cell(6, 18));
        driver.send(MapMsg::Tool(Tool::Picker));
        driver.click(driver.cell(29, 20));
        assert_eq!(driver.view(|view| view.tool()), Tool::Pencil);
        driver.click(driver.cell(12, 12));
        driver.send(MapMsg::Save);
    });
    let map = saved_map(&root);
    assert_eq!(map.get(2, 2), Some(5), "rectangle");
    assert_eq!(map.get(0, 31), Some(5), "flooded");
    assert_eq!(map.get(30, 31), Some(3), "the other bank is another region");
    assert_eq!(map.get(6, 18), Some(Map::EMPTY), "erased");
    assert_eq!(map.get(12, 12), Some(4), "picked then drawn");
}

#[test]
fn zoom_scroll_and_tile_set_choice() {
    let scratch = project("view");
    let root = scratch.0.clone();
    drive(&root, Theme::light(), None, |driver| {
        let before = driver.cell(20, 10);
        let after_wheel = |notch: i16, ctrl: bool| {
            let (x, y) = before;
            driver.stage.inject(Event::MouseWheel {
                delta: notch,
                horizontal: false,
                x,
                y,
                modifiers: Modifiers {
                    ctrl,
                    ..Modifiers::NONE
                },
            });
        };
        after_wheel(1, true);
        // The cell under the pointer stays near it.
        let zoomed = driver.cell(20, 10);
        assert!((zoomed.0 - before.0).abs() <= 8 && (zoomed.1 - before.1).abs() <= 8);
        after_wheel(-120, false);
        assert!(driver.cell(20, 10).1 < zoomed.1, "scrolled down");
        // Choosing no tile set, then undoing it.
        driver.send(MapMsg::TileSet(0));
        let palette = driver.view(|view| view.palette_point(driver.stage.ui(), 0, 0));
        assert_eq!(palette, None, "no tiles to show");
        assert!(driver.view(|view| view.has_unsaved_changes()));
        driver.send(MapMsg::Undo);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
    });
}

#[test]
fn the_tile_palette_is_large_on_a_large_screen_and_zooms() {
    let scratch = project("palette-zoom");
    let root = scratch.0.clone();
    let tile = |driver: &Driver<'_, '_>| {
        driver.stage.ui().capture().unwrap();
        driver.tile(4, 0).0 - driver.tile(3, 0).0
    };
    drive(&root, Theme::light(), None, move |driver| {
        let fitted = tile(driver);
        assert_eq!(fitted, 24);
        driver.send(MapMsg::PaletteZoom(2));
        assert_eq!(tile(driver), 40);
        // The tile under the pointer is still the one that is chosen.
        driver.click(driver.tile(4, 0));
        driver.click(driver.cell(2, 2));
        driver.send(MapMsg::Save);
        driver.send(MapMsg::PaletteFit);
        assert_eq!(tile(driver), fitted);
    });
    assert_eq!(saved_map(&root).get(2, 2), Some(4));
    let shot = Some("map-4k.png".to_string());
    let (width, height) = (Dip(3840.0), Dip(2160.0));
    drive_in(width, height, &root, Theme::dark(), shot, move |driver| {
        assert!(tile(driver) >= 88, "{}", tile(driver));
    });
}

#[test]
fn resize_fields_and_keyboard_shortcuts() {
    let scratch = project("resize");
    let root = scratch.0.clone();
    drive(&root, Theme::light(), None, |driver| {
        // The up arrow of the width field.
        let fields = driver.view(|view| view.size_field_points(driver.stage.ui()));
        let ((x, y), _) = fields.expect("the fields are laid out");
        driver.click((x + 30, y - 7));
        driver.send(MapMsg::Resize);
        driver.send(MapMsg::Save);
        let key = |key, ctrl| {
            driver.stage.inject(Event::KeyDown {
                key,
                modifiers: Modifiers {
                    ctrl,
                    ..Modifiers::NONE
                },
                repeat: 1,
                system: false,
            });
        };
        driver.click(driver.cell(2, 2));
        key(Key::R, false);
        assert_eq!(driver.view(|view| view.tool()), Tool::Rectangle);
        key(Key::Z, true);
        assert!(!driver.view(|view| view.has_unsaved_changes()), "undone");
        key(Key::Y, true);
        assert!(driver.view(|view| view.has_unsaved_changes()), "redone");
        key(Key::S, true);
    });
    let map = saved_map(&root);
    assert_eq!((map.width, map.height), (57, 32));
    assert_eq!(map.get(2, 2), Some(0));
}

#[test]
fn a_typed_size_is_applied() {
    let scratch = project("typed");
    let root = scratch.0.clone();
    drive(&root, Theme::light(), None, |driver| {
        let field = driver.view(|view| view.size_field_points(driver.stage.ui()));
        let (width, height) = field.expect("the fields are laid out");
        let key = |key| {
            driver.stage.inject(Event::KeyDown {
                key,
                modifiers: Modifiers::NONE,
                repeat: 1,
                system: false,
            });
        };
        for (at, text) in [(width, "40"), (height, "30")] {
            driver.click(at);
            key(Key::END);
            for _ in 0..3 {
                key(Key::BACK);
            }
            for c in text.chars() {
                driver.stage.inject(Event::Char(c));
            }
        }
        driver.send(MapMsg::Resize);
        driver.send(MapMsg::Save);
    });
    let map = saved_map(&root);
    assert_eq!((map.width, map.height), (40, 30));
}

#[test]
fn the_tile_set_is_read_again_on_request() {
    let scratch = project("reload");
    let root = scratch.0.clone();
    let sheet = root.join("gfx/tiles.png");
    drive(&root, Theme::light(), None, move |driver| {
        let last = |driver: &Driver<'_, '_>| {
            driver.view(|view| view.palette_point(driver.stage.ui(), 0, 4))
        };
        assert_eq!(last(driver), None);
        write_picture(&sheet, 64, 40, tile_pixel);
        driver.send(MapMsg::ReloadTiles);
        driver.stage.ui().capture().unwrap();
        assert!(last(driver).is_some(), "the new row of tiles shows");
    });
}

#[test]
fn a_failed_save_keeps_the_changes_and_says_so() {
    let scratch = project("readonly");
    let root = scratch.0.clone();
    let path = root.join("maps/level.map");
    let saves = drive(&root, Theme::light(), None, move |driver| {
        // A folder where the file was cannot be replaced by a file.
        fs::remove_file(&path).unwrap();
        fs::create_dir_all(path.join("in the way")).unwrap();
        driver.click(driver.cell(2, 2));
        driver.send(MapMsg::Save);
        assert!(driver.view(|view| view.has_unsaved_changes()));
    });
    assert!(saves.is_empty());
    assert_eq!(fs::read_dir(root.join("maps")).unwrap().count(), 1);
}

#[test]
fn closing_with_changes_asks_and_saves() {
    let scratch = project("close");
    let root = scratch.0.clone();
    let original = saved_map(&root);
    let draw = |driver: &Driver<'_, '_>| {
        driver.click(driver.cell(2, 2));
        driver.stage.emit(MapWindowMsg::Close);
    };
    let saves = drive(&root, Theme::light(), None, move |driver| {
        draw(driver);
        driver
            .stage
            .emit(MapWindowMsg::Answer(TaskDialogAction::Cancel));
        assert!(driver.view(|view| view.has_unsaved_changes()));
    });
    assert!(saves.is_empty());
    assert_eq!(saved_map(&root), original);

    let saves = drive(&root, Theme::light(), None, move |driver| {
        draw(driver);
        driver
            .stage
            .emit(MapWindowMsg::Answer(TaskDialogAction::Command(0)));
    });
    assert_eq!(saves.len(), 1);
    assert_eq!(saved_map(&root).get(2, 2), Some(0));
}

#[test]
fn the_window_opener_reports_its_state() {
    let scratch = project("opener");
    let root = scratch.0.clone();
    with_host(Theme::light(), move |backend, ui| {
        let missing = open_map(ui, &root, root.join("maps/none.map"), |_| {});
        assert!(missing.is_err());
        let window = open_map(ui, &root, root.join("maps/level.map"), |_| {}).unwrap();
        backend.pump(child());
        capture(backend, child(), "map-window.png");
        assert!(window.is_open() && !window.has_unsaved_changes());
        window.request_close();
        backend.pump(child());
        assert!(!window.is_open());
        assert_eq!(backend.window_count(), 1);
    });
    assert_eq!(level().width, 56);
}

#[test]
fn a_tile_set_chosen_with_the_arrow_keys_counts() {
    let scratch = project("arrows");
    let root = scratch.0.clone();
    assert_eq!(saved_map(&root).tiles.as_deref(), Some("gfx/tiles.png"));
    drive(&root, Theme::light(), None, |driver| {
        // The tile set's combo box, in the side panel.
        driver.stage.click(124, 128);
        for key in [Key::UP, Key::RETURN] {
            driver.stage.inject(Event::KeyDown {
                key,
                modifiers: Modifiers::NONE,
                repeat: 1,
                system: false,
            });
        }
        driver.send(MapMsg::Save);
    });
    assert_ne!(saved_map(&root).tiles.as_deref(), Some("gfx/tiles.png"));
}

#[test]
fn snapshots_of_the_map_editor() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let scratch = project("snap");
        let root = scratch.0.clone();
        drive(&root, theme, Some(format!("map-{name}.png")), |driver| {
            driver.drag(MouseButton::Left, driver.tile(0, 2), driver.tile(1, 3));
            let (x, y) = driver.cell(24, 10);
            driver.stage.hover(x, y);
        });
        drive(
            &root,
            theme,
            Some(format!("map-rectangle-{name}.png")),
            |driver| {
                driver.send(MapMsg::Tool(Tool::Rectangle));
                driver.send(MapMsg::Zoom(2));
                let (x, y) = driver.cell(20, 14);
                let modifiers = Modifiers::NONE;
                driver.stage.inject(Event::MouseDown {
                    x,
                    y,
                    button: MouseButton::Left,
                    modifiers,
                });
                let (x, y) = driver.cell(29, 19);
                driver.stage.inject(Event::MouseMove { x, y, modifiers });
            },
        );
        drive(
            &root,
            theme,
            Some(format!("map-unsaved-{name}.png")),
            |driver| {
                driver.click(driver.cell(2, 2));
                driver.stage.emit(MapWindowMsg::Close);
            },
        );
    }
}
