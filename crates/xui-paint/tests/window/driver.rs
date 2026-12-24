//! The shared driver: where things sit in an 800 x 600 window at 96 dpi, mouse
//! and key helpers, and [`session`], which builds the editor and hands a test
//! the running window.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use xui_canvas::snapshot::{Snapshot, Stage, render_with};
use xui_core::Dip;
use xui_core::backend::{Event, WidgetId};
use xui_core::geometry::Rect;
use xui_core::image::Image;
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::widget::{Menu, TaskDialogAction};
use xui_paint::model::Bitmap;
use xui_paint::view::{Command, Observer, PaintApp, Setup, SystemClipboard, menu_item};
use xui_paint::viewport::Viewport;
use xui_paint::{Msg, Storage};

pub const RED: [u8; 4] = [255, 0, 0, 255];
pub const BLUE: [u8; 4] = [0, 0, 255, 255];
pub const BLACK: [u8; 4] = [0, 0, 0, 255];
pub const WHITE: [u8; 4] = [255, 255, 255, 255];

pub const WIDTH: i32 = 800;
pub const HEIGHT: i32 = 600;

/// The size of a new picture.
const DOC: (u32, u32) = (320, 240);

/// The tool grid's cell and margin at the test DPI (96).
const TOOL_CELL: i32 = 32;
const TOOL_MARGIN: i32 = 4;
/// The Colors panel at the test DPI: padding, swatch, offset, button, cell.
const PAD: i32 = 8;
const SWATCH: i32 = 30;
const OFFSET: i32 = 14;
const BUTTON: i32 = 22;
const CELL: i32 = 18;

pub const CTRL: Modifiers = Modifiers {
    ctrl: true,
    ..Modifiers::NONE
};
pub const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::NONE
};
const CTRL_SHIFT: Modifiers = Modifiers {
    ctrl: true,
    shift: true,
    ..Modifiers::NONE
};

pub type Stg<'a> = Stage<'a, Msg>;
pub type Seen = Rc<RefCell<Observer>>;

/// Where the panels are. The canvas fills the middle of the window, so the
/// tool grid ends and the Colors panel starts at its edges.
#[derive(Clone, Copy, Debug)]
pub struct Areas {
    /// The canvas, in window pixels.
    pub canvas: Rect,
}

impl Areas {
    /// The window position of the top-left of pixel `at` of a `doc`-sized
    /// picture at 100%, through the real viewport mapping.
    pub fn picture(&self, doc: (u32, u32), at: (i32, i32)) -> (i32, i32) {
        let mut viewport = Viewport::new();
        viewport.clamp(doc, (self.canvas.width(), self.canvas.height()));
        let (x, y) = viewport.to_view(at.0, at.1);
        (self.canvas.left + x, self.canvas.top + y)
    }

    /// Like [`Areas::picture`] for a new picture.
    pub fn canvas_at(&self, x: i32, y: i32) -> (i32, i32) {
        self.picture(DOC, (x, y))
    }
}

/// The centre of tool `index` in the grid (two to a row).
pub fn tool_cell(areas: &Areas, index: i32) -> (i32, i32) {
    (
        TOOL_MARGIN + (index % 2) * TOOL_CELL + TOOL_CELL / 2,
        areas.canvas.top + TOOL_MARGIN + (index / 2) * TOOL_CELL + TOOL_CELL / 2,
    )
}

/// The centre of palette colour `index` (eight to a row, under the header).
pub fn swatch(areas: &Areas, index: i32) -> (i32, i32) {
    let header = PAD + OFFSET + SWATCH + PAD;
    (
        areas.canvas.right + PAD + (index % 8) * CELL + CELL / 2,
        areas.canvas.top + header + (index / 8) * CELL + CELL / 2,
    )
}

/// The middle of the primary swatch, which is in front.
pub fn primary_swatch(areas: &Areas) -> (i32, i32) {
    (
        areas.canvas.right + PAD + SWATCH / 2,
        areas.canvas.top + PAD + SWATCH / 2,
    )
}

/// A point of the secondary swatch the primary does not cover.
pub fn secondary_swatch(areas: &Areas) -> (i32, i32) {
    (
        areas.canvas.right + PAD + OFFSET + SWATCH - 3,
        areas.canvas.top + PAD + OFFSET + SWATCH - 3,
    )
}

/// The swap (`row` 0) or reset (`row` 1) button of the Colors panel.
pub fn colour_button(areas: &Areas, row: i32) -> (i32, i32) {
    (
        areas.canvas.right + PAD + OFFSET + SWATCH + PAD + BUTTON / 2,
        areas.canvas.top + PAD + row * (BUTTON + PAD / 2) + BUTTON / 2,
    )
}

pub fn down_with(at: (i32, i32), button: MouseButton, modifiers: Modifiers) -> Event {
    Event::MouseDown {
        x: at.0,
        y: at.1,
        button,
        modifiers,
    }
}

pub fn up_with(at: (i32, i32), button: MouseButton, modifiers: Modifiers) -> Event {
    Event::MouseUp {
        x: at.0,
        y: at.1,
        button,
        modifiers,
    }
}

pub fn down(x: i32, y: i32, button: MouseButton) -> Event {
    down_with((x, y), button, Modifiers::NONE)
}

pub fn up(x: i32, y: i32, button: MouseButton) -> Event {
    up_with((x, y), button, Modifiers::NONE)
}

pub fn click(stage: &Stg<'_>, at: (i32, i32), button: MouseButton) {
    stage.inject(down(at.0, at.1, button));
    stage.inject(up(at.0, at.1, button));
}

pub fn move_to(stage: &Stg<'_>, at: (i32, i32)) {
    stage.inject(Event::MouseMove {
        x: at.0,
        y: at.1,
        modifiers: Modifiers::NONE,
    });
}

/// Injects a drag from window `from` to `to` with `button`.
pub fn drag(stage: &Stg<'_>, from: (i32, i32), to: (i32, i32), button: MouseButton) {
    drag_with(stage, from, to, button, Modifiers::NONE);
}

/// Like [`drag`], with `modifiers` held.
pub fn drag_with(
    stage: &Stg<'_>,
    from: (i32, i32),
    to: (i32, i32),
    button: MouseButton,
    modifiers: Modifiers,
) {
    stage.inject(down_with(from, button, modifiers));
    stage.inject(Event::MouseMove {
        x: to.0,
        y: to.1,
        modifiers,
    });
    stage.inject(up_with(to, button, modifiers));
}

/// A key press with `modifiers`, to the focused widget (the canvas at start).
pub fn press_with(stage: &Stg<'_>, key: Key, modifiers: Modifiers) {
    stage.inject(Event::KeyDown {
        key,
        modifiers,
        repeat: 1,
        system: false,
    });
}

pub fn press(stage: &Stg<'_>, key: Key) {
    press_with(stage, key, Modifiers::NONE);
}

pub fn ctrl(stage: &Stg<'_>, key: Key) {
    press_with(stage, key, CTRL);
}

pub fn ctrl_shift(stage: &Stg<'_>, key: Key) {
    press_with(stage, key, CTRL_SHIFT);
}

/// Types `text` into the focused field.
pub fn type_text(stage: &Stg<'_>, text: &str) {
    for c in text.chars() {
        stage.inject(Event::Char(c));
    }
}

/// Replaces the focused field's text.
pub fn replace_text(stage: &Stg<'_>, text: &str) {
    ctrl(stage, Key::A);
    press(stage, Key::DELETE);
    type_text(stage, text);
}

/// Answers the "Save changes?" card with its second command, Don't Save.
/// Enter is Save and Esc is Cancel, so no key reaches it.
pub fn dont_save(stage: &Stg<'_>) {
    stage.emit(Msg::Unsaved(TaskDialogAction::Command(1)));
}

/// What a step can read back besides the observer.
pub struct Parts {
    pub areas: Areas,
    pub menu: Rc<Menu<Msg>>,
    pub canvas: WidgetId,
}

/// One picture kept in memory: what Save and Open reach without a path.
#[derive(Default)]
pub struct OnePicture(RefCell<Option<Vec<u8>>>);

impl Storage for OnePicture {
    fn save(&self, bytes: &[u8]) -> Result<(), String> {
        *self.0.borrow_mut() = Some(bytes.to_vec());
        Ok(())
    }

    fn load(&self) -> Option<Vec<u8>> {
        self.0.borrow().clone()
    }
}

/// Builds the editor and runs `step` in its window; the image is the window
/// as the step left it.
pub fn session(step: impl FnOnce(&Stg<'_>, &Seen, &Parts) + 'static) -> Image {
    let setup = Setup::new(Rc::new(OnePicture::default()));
    session_of(setup, |_| {}, step)
}

/// Like [`session`], with a system clipboard.
pub fn session_with_clipboard(
    system: Rc<dyn SystemClipboard>,
    step: impl FnOnce(&Stg<'_>, &Seen, &Parts) + 'static,
) -> Image {
    let setup = Setup::new(Rc::new(OnePicture::default()));
    session_of(setup, |app| app.set_system_clipboard(system), step)
}

/// Like [`session`], for a host's own `setup` and what it does to the app once
/// it is built.
pub fn session_of(
    setup: Setup,
    built: impl FnOnce(&mut PaintApp) + 'static,
    step: impl FnOnce(&Stg<'_>, &Seen, &Parts) + 'static,
) -> Image {
    let observer = Seen::default();
    let setup = setup.with_observer(Rc::clone(&observer));
    let handles = Rc::new(RefCell::new(None));
    let stored = Rc::clone(&handles);
    render_with(
        Snapshot::new(Dip(WIDTH as f32), Dip(HEIGHT as f32)),
        move |ui| {
            let mut app = PaintApp::build_with(ui, setup)?;
            built(&mut app);
            *stored.borrow_mut() = Some((app.menu(), app.canvas().id()));
            Ok(app)
        },
        move |stage| {
            let (menu, canvas) = handles.borrow_mut().take().expect("built");
            let areas = Areas {
                canvas: stage.ui().bounds(canvas),
            };
            let parts = Parts {
                areas,
                menu,
                canvas,
            };
            step(stage, &observer, &parts)
        },
    )
    .expect("render")
}

/// The placed areas of a fresh window, for reading pixels off an image.
pub fn session_areas() -> Areas {
    let slot = Rc::new(Cell::new(None));
    let keep = Rc::clone(&slot);
    session(move |_, _, parts| keep.set(Some(parts.areas)));
    slot.get().expect("the step ran")
}

/// Whether window pixel `(x, y)` of `image` is about `color`.
pub fn is(image: &Image, x: u32, y: u32, color: [u8; 4]) -> bool {
    image
        .pixel(x, y)
        .is_some_and(|pixel| (0..3).all(|c| pixel[c].abs_diff(color[c]) < 8))
}

/// Part `part` of the status bar: position, size, tool, message, zoom.
pub fn status(observer: &Seen, part: usize) -> String {
    observer.borrow().status[part].clone()
}

/// Leaves `image` in `target/snapshots` for a person to look at.
pub fn keep(image: &Image, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/snapshots");
    std::fs::create_dir_all(&folder).expect("a folder for snapshots");
    let png = Bitmap::from_image(image).encode_png().expect("encode");
    std::fs::write(folder.join(name), png).expect("write");
}

/// Whether the View menu's row for `command` has a check mark.
pub fn is_checked(parts: &Parts, command: Command) -> bool {
    let row = menu_item(Msg::Command(command)).expect("a row");
    parts.menu.is_checked(row)
}
