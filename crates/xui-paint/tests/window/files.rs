//! The Open and Save As pickers over a fake disk: choosing, cancelling,
//! overwriting, failing, and the start-up file. The formats are in
//! `formats.rs`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use xui_core::message::{Key, MouseButton};
use xui_core::widget::{Entry, FileSystem};
use xui_paint::model::Bitmap;
use xui_paint::view::{Report, Setup};
use xui_paint::{Msg, Storage};

use super::driver::{self, *};

/// Files by absolute path, shared by the fake filesystem and the store.
#[derive(Default)]
pub struct Disk {
    pub files: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
    /// Whether every write fails, as on a full disk.
    pub fail_writes: Cell<bool>,
}

impl Disk {
    pub fn with(files: &[(&str, Vec<u8>)]) -> Rc<Disk> {
        let disk = Rc::new(Disk::default());
        for (path, bytes) in files {
            disk.files.borrow_mut().insert(path.into(), bytes.clone());
        }
        disk
    }

    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        self.files.borrow().get(Path::new(path)).cloned()
    }
}

struct FakeFs(Rc<Disk>);

impl FileSystem for FakeFs {
    fn list(&self, dir: &Path) -> io::Result<Vec<Entry>> {
        Ok(self
            .0
            .files
            .borrow()
            .keys()
            .filter(|path| path.parent() == Some(dir))
            .map(|path| Entry {
                name: OsString::from(path.file_name().unwrap()),
                is_dir: false,
                size: None,
                modified: None,
            })
            .collect())
    }

    fn is_dir(&self, path: &Path) -> bool {
        path == Path::new("/")
    }

    fn exists(&self, path: &Path) -> bool {
        self.is_dir(path) || self.0.files.borrow().contains_key(path)
    }

    fn home(&self) -> Option<PathBuf> {
        Some(PathBuf::from("/"))
    }

    fn roots(&self) -> Vec<PathBuf> {
        vec![PathBuf::from("/")]
    }
}

struct DiskStorage {
    disk: Rc<Disk>,
    startup: Option<PathBuf>,
}

impl Storage for DiskStorage {
    fn save(&self, _bytes: &[u8]) -> Result<(), String> {
        Err("path-less save is not used with dialogs".to_string())
    }

    fn load(&self) -> Option<Vec<u8>> {
        self.load_from(self.startup.as_deref()?)
    }

    fn available(&self) -> bool {
        true
    }

    fn save_to(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        if self.disk.fail_writes.get() {
            return Err("disk full".to_string());
        }
        self.disk
            .files
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn load_from(&self, path: &Path) -> Option<Vec<u8>> {
        self.disk.files.borrow().get(path).cloned()
    }

    fn supports_paths(&self) -> bool {
        true
    }

    fn default_path(&self) -> Option<PathBuf> {
        self.startup.clone()
    }
}

/// What a step reads: the observer, the layout, the disk and the reports the
/// editor made.
pub struct Ctx {
    pub observer: Seen,
    pub areas: Areas,
    pub disk: Rc<Disk>,
    pub reports: Rc<RefCell<Vec<Report>>>,
}

impl Ctx {
    pub fn status(&self) -> String {
        driver::status(&self.observer, 3)
    }

    pub fn size(&self) -> String {
        driver::status(&self.observer, 1)
    }

    pub fn title(&self) -> String {
        self.observer.borrow().title.clone()
    }

    pub fn dirty(&self) -> bool {
        self.observer.borrow().dirty
    }

    pub fn history(&self) -> (usize, usize) {
        self.observer.borrow().history
    }

    pub fn layers(&self) -> usize {
        self.observer.borrow().layers.len()
    }
}

/// Runs `step` in an editor with pickers over `disk`, whose start-up file is
/// `startup`.
pub fn session(
    disk: &Rc<Disk>,
    startup: Option<&str>,
    step: impl FnOnce(&Stg<'_>, &Ctx) + 'static,
) {
    let storage = Rc::new(DiskStorage {
        disk: Rc::clone(disk),
        startup: startup.map(PathBuf::from),
    });
    let setup = Setup::new(storage).with_files(Rc::new(FakeFs(Rc::clone(disk))));
    let reports = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&reports);
    let disk = Rc::clone(disk);
    session_of(
        setup,
        move |app| app.set_reporter(move |report| sink.borrow_mut().push(report.clone())),
        move |stage, observer, parts| {
            let ctx = Ctx {
                observer: Rc::clone(observer),
                areas: parts.areas,
                disk,
                reports,
            };
            step(stage, &ctx)
        },
    );
}

/// A white picture as a PNG file.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    Bitmap::white(width, height).encode_png().unwrap()
}

fn draw_a_dot(stage: &Stg<'_>, ctx: &Ctx) {
    click(stage, ctx.areas.canvas_at(60, 40), MouseButton::Left);
}

#[test]
fn open_loads_the_chosen_png() {
    let disk = Disk::with(&[("/a.png", png(50, 30))]);
    session(&disk, None, |stage, ctx| {
        ctrl(stage, Key::O);
        type_text(stage, "a.png");
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "Opened a.png");
        assert_eq!(ctx.size(), "50 x 30");
        assert!(
            !ctx.observer.borrow().can_undo,
            "opening starts a fresh history"
        );
    });
}

#[test]
fn a_corrupt_png_keeps_the_canvas() {
    let disk = Disk::with(&[("/bad.png", b"not a png".to_vec())]);
    session(&disk, None, |stage, ctx| {
        draw_a_dot(stage, ctx);
        assert!(ctx.observer.borrow().can_undo);
        ctrl(stage, Key::O);
        // The dot is unsaved, so Open asks first; Don't Save goes on.
        dont_save(stage);
        type_text(stage, "bad.png");
        press(stage, Key::RETURN);
        assert!(ctx.status().starts_with("Open failed"), "{}", ctx.status());
        assert_eq!(ctx.size(), "320 x 240");
        assert!(
            ctx.observer.borrow().can_undo,
            "the document was not replaced"
        );
    });
}

#[test]
fn cancelling_the_open_dialog_does_nothing() {
    let disk = Disk::with(&[("/a.png", png(50, 30))]);
    session(&disk, None, |stage, ctx| {
        draw_a_dot(stage, ctx);
        ctrl(stage, Key::O);
        dont_save(stage);
        press(stage, Key::ESCAPE);
        assert_eq!(ctx.status(), "");
        assert_eq!(ctx.size(), "320 x 240");
        assert!(ctx.observer.borrow().can_undo);
        // Drawing works again once the dialog is gone.
        let (x, y) = ctx.areas.canvas_at(90, 90);
        move_to(stage, (x, y));
        assert_eq!(ctx.observer.borrow().cursor, Some((90, 90)));
    });
}

#[test]
fn save_writes_a_png_and_a_second_save_reuses_the_path() {
    let disk = Rc::new(Disk::default());
    session(&disk, None, |stage, ctx| {
        draw_a_dot(stage, ctx);
        ctrl(stage, Key::S);
        // The suggested name is untitled.png.
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "Saved untitled.png");
        let bytes = ctx.disk.get("/untitled.png");
        let saved = Bitmap::decode(&bytes.expect("the file was written")).unwrap();
        assert_eq!(saved.size(), (320, 240));

        // A second Save writes there without a dialog.
        ctx.disk.files.borrow_mut().clear();
        ctrl(stage, Key::S);
        assert_eq!(ctx.status(), "Saved untitled.png");
        assert!(ctx.disk.get("/untitled.png").is_some());
    });
}

#[test]
fn save_appends_png_when_the_extension_is_missing() {
    let disk = Rc::new(Disk::default());
    session(&disk, None, |stage, ctx| {
        ctrl(stage, Key::S);
        replace_text(stage, "drawing");
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "Saved drawing.png");
        assert!(ctx.disk.get("/drawing.png").is_some());
    });
}

#[test]
fn an_appended_extension_never_replaces_an_unseen_file() {
    let disk = Disk::with(&[("/drawing.png", b"precious".to_vec())]);
    session(&disk, None, |stage, ctx| {
        ctrl(stage, Key::S);
        replace_text(stage, "drawing");
        press(stage, Key::RETURN);
        assert!(ctx.status().starts_with("Not saved"), "{}", ctx.status());
        assert_eq!(ctx.disk.get("/drawing.png").unwrap(), b"precious");
    });
}

#[test]
fn overwriting_an_existing_file_asks_the_dialog_to_confirm() {
    let disk = Disk::with(&[("/untitled.png", b"old".to_vec())]);
    session(&disk, None, |stage, ctx| {
        ctrl(stage, Key::S);
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "", "the picker is confirming, nothing saved");
        assert_eq!(ctx.disk.get("/untitled.png").unwrap(), b"old");
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "Saved untitled.png");
        assert_ne!(ctx.disk.get("/untitled.png").unwrap(), b"old");
    });
}

#[test]
fn a_failed_write_reports_and_keeps_the_document() {
    let disk = Rc::new(Disk::default());
    disk.fail_writes.set(true);
    session(&disk, None, |stage, ctx| {
        draw_a_dot(stage, ctx);
        ctrl(stage, Key::S);
        press(stage, Key::RETURN);
        assert!(ctx.status().starts_with("Save failed"), "{}", ctx.status());
        assert!(ctx.status().contains("disk full"));
        assert!(ctx.observer.borrow().can_undo, "the document is intact");
        assert!(ctx.disk.files.borrow().is_empty());

        // The path was not adopted: the next Save asks again, and works once
        // the disk recovers.
        ctx.disk.fail_writes.set(false);
        ctrl(stage, Key::S);
        press(stage, Key::RETURN);
        assert_eq!(ctx.status(), "Saved untitled.png");
    });
}

#[test]
fn cancelling_save_as_writes_nothing() {
    let disk = Rc::new(Disk::default());
    session(&disk, None, |stage, ctx| {
        ctrl(stage, Key::S);
        press(stage, Key::ESCAPE);
        assert_eq!(ctx.status(), "");
        assert!(ctx.disk.files.borrow().is_empty());
    });
}

#[test]
fn the_start_up_file_loads_without_a_dialog_and_becomes_the_save_target() {
    let disk = Disk::with(&[("/start.png", png(40, 20))]);
    session(&disk, Some("/start.png"), |stage, ctx| {
        stage.emit(Msg::OpenStartup);
        assert_eq!(ctx.size(), "40 x 20");
        ctx.disk.files.borrow_mut().clear();
        stage.emit(Msg::Save);
        assert_eq!(ctx.status(), "Saved start.png");
        assert!(ctx.disk.get("/start.png").is_some());
    });
}

#[test]
fn a_missing_start_up_file_is_reported() {
    let disk = Rc::new(Disk::default());
    session(&disk, Some("/gone.png"), |stage, ctx| {
        stage.emit(Msg::OpenStartup);
        assert!(ctx.status().starts_with("Open failed"));
        assert_eq!(ctx.size(), "320 x 240");
    });
}
