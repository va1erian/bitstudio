//! Shared by the headless UI tests: scratch folders, a sample project and a
//! host window on the offscreen backend. Nothing here opens a real window.

// Each test binary uses part of this module.
#![allow(dead_code)]

pub mod driver;

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use bitstudio_editors::{Asset, EditorError, EditorWindow};
use rivet_mir::Target;
use xui_canvas::OffscreenBackend;
use xui_core::app::{App, Ui, run_app};
use xui_core::backend::{PlatformSpec, WindowId};
use xui_core::image::Image;
use xui_core::{Dip, Theme};

/// A folder that is removed when dropped.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "bitstudio-editors-{name}-{}-{number}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("gfx")).unwrap();
        fs::create_dir_all(path.join("maps")).unwrap();
        Scratch(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Where the tests leave pictures for a person to look at.
pub fn snapshot_path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/snapshots");
    fs::create_dir_all(&folder).unwrap();
    folder.join(name)
}

pub fn write_picture(path: &Path, width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) {
    let pixels = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect();
    let picture = rivet_assets::Picture {
        width,
        height,
        pixels,
    };
    fs::write(path, picture.encode_png().unwrap()).unwrap();
}

pub fn read_picture(path: &Path) -> rivet_assets::Picture {
    rivet_assets::Picture::decode_png(&fs::read(path).unwrap()).unwrap()
}

/// A 16x16 ball with a see-through shadow and a transparent surround.
pub fn ball(x: u32, y: u32) -> [u8; 4] {
    let (dx, dy) = (x as i32 * 2 - 15, y as i32 * 2 - 13);
    let distance = dx * dx + dy * dy;
    if distance <= 140 {
        match (dx + 5) * (dx + 5) + (dy + 5) * (dy + 5) {
            0..=14 => [255, 236, 200, 255],
            15..=110 => [232, 96, 64, 255],
            _ => [168, 48, 56, 255],
        }
    } else if distance <= 170 {
        [72, 24, 48, 255]
    } else if y >= 14 && (3..13).contains(&x) {
        [0, 0, 0, 96]
    } else {
        [0, 0, 0, 0]
    }
}

struct Host;

impl App for Host {
    type Msg = ();

    fn update(&mut self, _msg: (), _ui: &mut Ui<()>) {}
}

/// Runs `body` with a host window on an offscreen backend, as the IDE would.
/// The first window `body` opens is [`CHILD`].
pub fn with_host(theme: Theme, body: impl FnOnce(&Rc<OffscreenBackend>, &Ui<()>) + 'static) {
    let backend = Rc::new(OffscreenBackend::new());
    let slot: Rc<std::cell::RefCell<Option<Ui<()>>>> = Rc::default();
    let weak = Rc::downgrade(&backend);
    let hook_slot = Rc::clone(&slot);
    let ran = Rc::new(std::cell::Cell::new(false));
    let done = Rc::clone(&ran);
    backend.set_run_hook(move || {
        let backend = weak.upgrade().unwrap();
        let ui = hook_slot.borrow_mut().take().unwrap();
        body(&backend, &ui);
        done.set(true);
    });
    let spec = PlatformSpec::new("host").size(Dip(200.0), Dip(100.0));
    run_app(backend.clone(), spec, move |ui| {
        ui.set_theme(theme);
        *slot.borrow_mut() = Some(ui.clone());
        Host
    })
    .unwrap();
    assert!(ran.get(), "the body ran");
}

pub fn child() -> WindowId {
    WindowId::from_raw(2)
}

/// Saves what `window` shows as `target/snapshots/<name>`.
pub fn capture(backend: &OffscreenBackend, window: WindowId, name: &str) -> Image {
    let image = backend.render(window).expect("the window renders");
    let image = Image::from_rgba(image.width, image.height, image.pixels).unwrap();
    image.save_png(snapshot_path(name)).unwrap();
    image
}

/// An 8x4 tile set: bricks, turf, stone, water, a ladder, clouds, plants,
/// a coin, spikes, a crate and a 2x2 block.
pub fn tile_pixel(x: u32, y: u32) -> [u8; 4] {
    let tile = y / 8 * 8 + x / 8;
    let (x, y) = (x % 8, y % 8);
    let rgb = |r, g, b| [r, g, b, 255];
    let noise = (x * 7 + y * 13 + x * y) % 11;
    let clear = [0, 0, 0, 0];
    let brick = |body, mortar| {
        let seam = y % 4 == 3 || (x + if y < 4 { 0 } else { 4 }) % 8 == 7;
        if seam { mortar } else { body }
    };
    match tile {
        0 => brick(rgb(188, 84, 52), rgb(232, 176, 140)),
        1 => brick(rgb(124, 56, 48), rgb(172, 112, 96)),
        2 if y < 3 || (y == 3 && x % 3 == 0) => {
            if noise < 4 {
                rgb(132, 204, 72)
            } else {
                rgb(76, 164, 60)
            }
        }
        2 | 3 => {
            if noise < 2 {
                rgb(100, 68, 44)
            } else {
                rgb(148, 100, 60)
            }
        }
        4 => match (x, y) {
            (0, _) | (_, 0) => rgb(188, 188, 200),
            (7, _) | (_, 7) => rgb(84, 84, 104),
            _ => rgb(136, 136, 152),
        },
        5 if y < 2 => {
            if (x + y) % 4 < 2 {
                rgb(208, 236, 255)
            } else {
                clear
            }
        }
        5 | 6 => {
            if y % 4 == 2 && x % 5 < 2 {
                rgb(132, 188, 252)
            } else {
                rgb(52, 108, 212)
            }
        }
        7 if x == 1 || x == 6 || y % 3 == 1 => rgb(216, 164, 84),
        8..=10 => {
            let dy = y as i32 - 7;
            let dx = match tile {
                8 => x as i32 - 7,
                10 => x as i32,
                _ => 0,
            };
            if dx * dx + dy * dy <= 46 {
                rgb(244, 248, 255)
            } else {
                clear
            }
        }
        11 if (x as i32 - 4).pow(2) + (y as i32 - 7).pow(2) <= 18 => rgb(44, 132, 68),
        12 if (x as i32 - 3).pow(2) + (y as i32 - 3).pow(2) <= 4 => rgb(240, 100, 160),
        12 if x == 3 && y > 4 => rgb(56, 140, 60),
        13 if (2 * x as i32 - 7).pow(2) + (2 * y as i32 - 7).pow(2) <= 34 => {
            if x == 3 || x == 4 {
                rgb(255, 240, 140)
            } else {
                rgb(232, 176, 32)
            }
        }
        14 if y >= 3 && (x % 4).abs_diff(2) <= (y - 3) / 2 => rgb(200, 204, 216),
        15 => {
            if x == 0 || y == 0 || x == 7 || y == 7 || x == y || x + y == 7 {
                rgb(108, 68, 32)
            } else {
                rgb(196, 140, 72)
            }
        }
        16 | 17 | 24 | 25 => {
            let big = (x + 8 * (tile % 2), y + 8 * u32::from(tile >= 24));
            let edge = big.0 == 0 || big.1 == 0 || big.0 == 15 || big.1 == 15;
            let mark = (6..10).contains(&big.0) && ((4..9).contains(&big.1) || big.1 == 11);
            if edge {
                rgb(120, 72, 20)
            } else if mark {
                rgb(255, 255, 255)
            } else {
                rgb(240, 172, 48)
            }
        }
        _ => clear,
    }
}

/// A 56x32 level drawn with [`tile_pixel`]'s tiles.
pub fn level() -> rivet_assets::Map {
    let mut map = rivet_assets::Map::new(56, 32);
    map.tiles = Some("gfx/tiles.png".to_string());
    let mut row = |x: u16, y: u16, tiles: &[u16]| {
        for (i, &tile) in tiles.iter().enumerate() {
            map.set(x + i as u16, y, tile);
        }
    };
    for x in 0..56 {
        if !(22..28).contains(&x) {
            row(x, 24, &[2]);
            for y in 25..32 {
                row(x, y, &[3]);
            }
        } else {
            row(x, 26, &[5]);
            for y in 27..32 {
                row(x, y, &[6]);
            }
        }
    }
    for (x, y) in [(3, 4), (17, 2), (30, 6), (45, 3)] {
        row(x, y, &[8, 9, 9, 10]);
    }
    row(6, 18, &[0, 0, 0, 0, 0, 0]);
    row(8, 17, &[13, 13]);
    row(15, 14, &[1, 1, 16, 17, 1, 1]);
    row(17, 15, &[24, 25]);
    row(29, 20, &[4, 4, 4, 4, 4]);
    for y in 20..24 {
        row(33, y, &[7]);
    }
    row(36, 16, &[0, 0, 0, 0, 0, 0, 0]);
    row(38, 15, &[13, 13, 13]);
    row(2, 23, &[11, 11, 12]);
    row(11, 23, &[12]);
    row(40, 23, &[15, 15, 14, 14]);
    row(41, 22, &[15]);
    map
}

/// A scratch project with the tile set and `maps/level.map`.
pub fn project(name: &str) -> Scratch {
    let scratch = Scratch::new(name);
    write_picture(&scratch.0.join("gfx/tiles.png"), 64, 32, tile_pixel);
    write_picture(&scratch.0.join("gfx/ball.png"), 16, 16, ball);
    fs::write(scratch.0.join("maps/level.map"), level().to_text()).unwrap();
    scratch
}

/// Opens the picture at `path` in a window of its own, which stays one.
pub fn open_picture(
    ui: &Ui<()>,
    path: impl Into<PathBuf>,
    target: Target,
    on_saved: impl Fn(&Path) + 'static,
) -> Result<EditorWindow, EditorError> {
    Asset::picture(path, target, on_saved)?.in_window(ui, Rc::new(|_| {}))
}

/// Opens the map `name` of the project at `root` in the same way.
pub fn open_map(ui: &Ui<()>, root: &Path, name: &str) -> Result<EditorWindow, EditorError> {
    Asset::map(root, root.join(name), |_| {})?.in_window(ui, Rc::new(|_| {}))
}
