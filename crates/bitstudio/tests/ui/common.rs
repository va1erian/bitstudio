//! Drives the window headlessly: no window is opened and no sound is played.

use bitstudio::assets::EditorWindows;
use bitstudio::model::settings::{Settings, SettingsStore};
use bitstudio::report::{Report, State};
use bitstudio::testing::TempFolder;
use bitstudio::ui::{Clipboard, Config, Msg, Studio};
use rivet_project::TEMPLATES;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use xui::backend::Event;
use xui::image::Image;
use xui::message::{Key, Modifiers};
use xui::xui_canvas::snapshot::{Snapshot, Stage, render_with};
use xui::{Dip, Theme};

/// The size of the pictures.
pub const WIDTH: f32 = 1440.0;
/// The size of the pictures.
pub const HEIGHT: f32 = 900.0;

/// A temporary folder with a settings file (sound off) and, when asked, a
/// project made from a template.
pub struct Fixture {
    pub folder: TempFolder,
    /// What the window has copied.
    pub clipboard: Rc<RefCell<String>>,
}

impl Fixture {
    pub fn new(label: &str) -> Fixture {
        let folder = TempFolder::new(label);
        let store = SettingsStore::at(folder.path().join("settings.toml"));
        let settings = Settings {
            sound: false,
            ..Settings::default()
        };
        store.save(&settings).unwrap();
        Fixture {
            folder,
            clipboard: Rc::default(),
        }
    }

    pub fn store(&self) -> SettingsStore {
        SettingsStore::at(self.folder.path().join("settings.toml"))
    }

    /// Creates the starter project in `game`.
    pub fn starter(&self) -> PathBuf {
        let root = self.folder.path().join("game");
        TEMPLATES[0].create(&root, "Star catcher").unwrap();
        root
    }

    pub fn config(&self, open: Option<&Path>) -> Config {
        Config {
            settings: self.store(),
            open: open.map(Path::to_path_buf),
            players: None,
            projects_folder: self.folder.path().join("projects"),
            editors: Box::new(EditorWindows::default()),
            clipboard: Clipboard::Private(self.clipboard.clone()),
        }
    }
}

/// The live window of a test.
pub struct Driver<'a, 'b> {
    pub stage: &'a Stage<'b, Msg>,
    pub report: Report,
}

impl Driver<'_, '_> {
    pub fn state(&self) -> State {
        self.report.borrow().clone()
    }

    pub fn send(&self, msg: Msg) {
        self.stage.emit(msg);
    }

    /// Sends `messages` in one step of the window. What worker threads send is
    /// taken in only between steps, so none of the messages can come after the
    /// end of a build that one of them starts, however quick the build is.
    pub fn at_once<const N: usize>(&self, messages: [Msg; N]) {
        let mut messages = messages.into_iter().peekable();
        while let Some(message) = messages.next() {
            if messages.peek().is_some() {
                // Only queued: the step comes with the last one.
                self.stage.ui().emit(message);
            } else {
                self.send(message);
            }
        }
    }

    /// Lets the worker threads deliver until `ready`, ticking the clock.
    pub fn until(&self, what: &str, ready: impl Fn(&State) -> bool) {
        let start = Instant::now();
        loop {
            self.stage.inject(Event::Wake);
            if ready(&self.report.borrow()) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(60),
                "timed out waiting for {what}: {:?}",
                self.state()
            );
            std::thread::sleep(Duration::from_millis(10));
            self.send(Msg::Tick);
        }
    }

    pub fn checked(&self) {
        self.until("the check", |s| s.checks > 0 && !s.checking);
    }

    /// Double clicks the file `name` in the explorer.
    pub fn open(&self, name: &str) {
        let files = self.state().files;
        let row = files.iter().position(|f| f == name);
        self.send(Msg::TreeActivate(row.expect("the file is listed")));
    }

    pub fn key(&self, key: Key, down: bool) {
        let modifiers = Modifiers::NONE;
        self.stage.inject(if down {
            Event::KeyDown {
                key,
                modifiers,
                repeat: 1,
                system: false,
            }
        } else {
            Event::KeyUp {
                key,
                modifiers,
                system: false,
            }
        });
    }

    pub fn shortcut(&self, key: Key, ctrl: bool, shift: bool) {
        self.stage.inject(Event::KeyDown {
            key,
            modifiers: Modifiers {
                ctrl,
                shift,
                ..Modifiers::NONE
            },
            repeat: 1,
            system: false,
        });
    }

    pub fn type_text(&self, text: &str) {
        for c in text.chars() {
            if c == '\n' {
                self.key(Key::RETURN, true);
            } else {
                self.stage.inject(Event::Char(c));
            }
        }
    }
}

/// Builds the window, runs `step` and returns the picture and the last state.
pub fn drive(
    theme: Theme,
    config: Config,
    step: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> (Image, State) {
    let snapshot = Snapshot::new(Dip(WIDTH), Dip(HEIGHT)).theme(theme);
    drive_in(snapshot, config, step)
}

/// The same in a window as `snapshot` describes it.
pub fn drive_in(
    snapshot: Snapshot,
    config: Config,
    step: impl FnOnce(&Driver<'_, '_>) + 'static,
) -> (Image, State) {
    let report = Report::default();
    let inner = report.clone();
    let outer = report.clone();
    let image = render_with(
        snapshot,
        move |ui| Studio::build(ui, config, inner),
        move |stage| {
            step(&Driver {
                stage,
                report: outer,
            });
        },
    )
    .expect("the window renders");
    let state = report.borrow().clone();
    (image, state)
}

/// Saves a picture under the workspace's `target/snapshots`.
pub fn save(image: &Image, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/snapshots");
    std::fs::create_dir_all(&folder).unwrap();
    image.save_png(folder.join(format!("{name}.png"))).unwrap();
}
