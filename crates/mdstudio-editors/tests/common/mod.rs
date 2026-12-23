//! Shared by the headless UI tests: scratch folders, a sample project and a
//! host window on the offscreen backend. Nothing here opens a real window.

// Each test binary uses part of this module.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use rivet_assets::Picture;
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
            "mdstudio-editors-{name}-{}-{number}",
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
    let picture = Picture {
        width,
        height,
        pixels,
    };
    fs::write(path, picture.encode_png().unwrap()).unwrap();
}

pub fn read_picture(path: &Path) -> Picture {
    Picture::decode_png(&fs::read(path).unwrap()).unwrap()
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
