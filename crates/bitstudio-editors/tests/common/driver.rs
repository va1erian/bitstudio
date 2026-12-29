//! An editor's window without a real window, driven through injected input.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bitstudio_editors::{
    FileView, FileWindow, LevelFile, LevelMsg, LevelView, LevelWindowMsg, MapFile, MapView,
    MapWindowMsg, MeshFile, MeshMsg, MeshView, WindowMsg,
};
use rivet_assets::Map;
use xui_canvas::snapshot::{Snapshot, SnapshotError, Stage, render_with};
use xui_core::app::{App, Ui};
use xui_core::backend::{BackendError, Event};
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::{Dip, Theme};

use super::snapshot_path;

type Window<V> = Rc<RefCell<Option<FileWindow<V>>>>;

/// Lets a test ask the running window where things are.
struct Shared<V: FileView>(Window<V>);

impl<V: FileView> App for Shared<V> {
    type Msg = WindowMsg<V::Msg>;

    fn update(&mut self, msg: Self::Msg, ui: &mut Ui<Self::Msg>) {
        if let Some(window) = self.0.borrow_mut().as_mut() {
            window.update(msg, ui);
        }
    }
}

type Maps = MapView<MapWindowMsg>;
pub type Levels = LevelView<LevelWindowMsg>;

pub struct Driver<'a, 'b, V: FileView = Maps> {
    pub stage: &'a Stage<'b, WindowMsg<V::Msg>>,
    window: Window<V>,
}

impl Driver<'_, '_, Levels> {
    /// Where a place of the level is on the window.
    pub fn at(&self, spot: [f64; 3]) -> (i32, i32) {
        self.view(|view| view.spot_point(self.stage.ui(), spot))
            .unwrap_or_else(|| panic!("{spot:?} is not on screen"))
    }

    /// Writes something into a field, see [`LevelView::field_point`].
    pub fn write(&self, msg: LevelMsg, number: usize, text: &str) {
        let point = self.view(|view| view.field_point(self.stage.ui(), msg, number));
        self.write_at(
            point.unwrap_or_else(|| panic!("no field for {msg:?}")),
            text,
        );
    }
}

impl Driver<'_, '_, MeshView> {
    /// Where a place of the mesh is on the window.
    pub fn at(&self, spot: [f64; 3]) -> (i32, i32) {
        self.view(|view| view.spot_point(self.stage.ui(), spot))
            .unwrap_or_else(|| panic!("{spot:?} is not on screen"))
    }

    /// Writes something into a field, see [`MeshView::field_point`].
    pub fn write(&self, msg: MeshMsg, number: usize, text: &str) {
        let point = self.view(|view| view.field_point(self.stage.ui(), msg, number));
        self.write_at(
            point.unwrap_or_else(|| panic!("no field for {msg:?}")),
            text,
        );
    }
}

impl<V: FileView> Driver<'_, '_, V> {
    /// Writes something into the field that is there.
    fn write_at(&self, (x, y): (i32, i32), text: &str) {
        // Beside the arrows that some have.
        self.click((x - 15, y));
        self.key(Key::END, false);
        for _ in 0..12 {
            self.key(Key::BACK, false);
        }
        for letter in text.chars() {
            self.stage.inject(Event::Char(letter));
        }
        self.key(Key::RETURN, false);
    }
}

impl Driver<'_, '_> {
    pub fn cell(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.cell_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("cell {x},{y} is not on screen"))
    }

    pub fn tile(&self, x: u16, y: u16) -> (i32, i32) {
        self.view(|view| view.palette_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("tile {x},{y} is not on screen"))
    }

    /// The pixel `x`, `y` of the level.
    pub fn spot(&self, x: i32, y: i32) -> (i32, i32) {
        self.view(|view| view.spot_point(self.stage.ui(), x, y))
            .unwrap_or_else(|| panic!("pixel {x},{y} is not on screen"))
    }
}

impl<V: FileView> Driver<'_, '_, V> {
    pub fn view<T>(&self, ask: impl FnOnce(&V) -> T) -> T {
        ask(self.window.borrow().as_ref().unwrap().view())
    }

    pub fn key(&self, key: Key, ctrl: bool) {
        self.stage.inject(Event::KeyDown {
            key,
            modifiers: Modifiers {
                ctrl,
                ..Modifiers::NONE
            },
            repeat: 1,
            system: false,
        });
    }

    pub fn drag(&self, button: MouseButton, from: (i32, i32), to: (i32, i32)) {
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

    pub fn click(&self, at: (i32, i32)) {
        self.drag(MouseButton::Left, at, at);
    }

    pub fn send(&self, msg: V::Msg) {
        self.stage.emit(WindowMsg::View(msg));
    }
}

/// Runs `script` against a window on `maps/level.map` of `root`, returning the
/// paths reported saved.
pub fn drive(
    root: &Path,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    drive_in((1100.0, 720.0), root, "maps/level.map", theme, shot, script)
}

/// Like [`drive`], in a window of this size and with this map.
pub fn drive_in(
    size: (f32, f32),
    root: &Path,
    map: &str,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> Vec<PathBuf> {
    let file = MapFile::load(root, root.join(map)).unwrap();
    drive_file(size, file, theme, shot, script)
}

/// Runs `script` against a window on the level at `path` of `root`.
pub fn drive_level(
    root: &Path,
    path: &str,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_, Levels>) + 'static,
) -> Vec<PathBuf> {
    let file = LevelFile::load(root, root.join(path)).unwrap();
    drive_file((1100.0, 720.0), file, theme, shot, script)
}

/// Runs `script` against a window on the mesh at `path` of `root`.
pub fn drive_mesh(
    root: &Path,
    path: &str,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_, MeshView>) + 'static,
) -> Vec<PathBuf> {
    let file = MeshFile::load(root, root.join(path)).unwrap();
    drive_file((1100.0, 720.0), file, Theme::dark(), shot, script)
}

fn drive_file<V: FileView>(
    (width, height): (f32, f32),
    file: V::File,
    theme: Theme,
    shot: Option<String>,
    script: impl FnOnce(&Driver<'_, '_, V>) + 'static,
) -> Vec<PathBuf> {
    let saves: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    let window: Window<V> = Rc::default();
    let (report, slot, driven) = (Rc::clone(&saves), Rc::clone(&window), Rc::clone(&window));
    let outcome = render_with(
        Snapshot::new(Dip(width), Dip(height)).theme(theme),
        move |ui| {
            let built = FileWindow::<V>::build(ui, file, move |path| {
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

pub fn saved_map(root: &Path) -> Map {
    Map::parse(&fs::read_to_string(root.join("maps/level.map")).unwrap()).unwrap()
}
