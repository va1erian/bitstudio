//! The window layout and the state mirror a host or test can read.
//!
//! ```text
//! +--------------------------------------------------------+
//! | File Edit View Image Layers Adjustments Palette        |  menu bar
//! | Paintbrush   Width: [4]   Hardness: [100]              |  tool options bar
//! +----+----------------------------------+----------------+
//! |tool|                                  | Colors         |
//! |grid|  canvas (or the colour editor)   | primary/second |
//! | 2  |                                  | palette        |
//! |    |                                  | final colours  |
//! |    |                                  | Layers, History|
//! +----+----------------------------------+----------------+
//! | 100, 40 | 320 x 240 | Pencil | message                 |  status bar
//! +--------------------------------------------------------+
//! ```
//!
//! The right column holds the Colors panel, the finished colours, the Layers panel with its button
//! strip and the collapsible History list ([`super::sidebar`]). The Map Preview
//! panel ([`super::preview`]) opens between the canvas and that column.

use std::rc::Rc;

use xui_core::Dip;
use xui_core::app::Ui;
use xui_core::arrange::{Handle, LayoutExt, build, column, row, stack, status_bar};
use xui_core::backend::Result;
use xui_core::widget::{Menu, StatusBar};

use super::coloredit::ColorEditor;
use super::dialogs::Frames;
use super::layerprops::LayerPropsDialog;
use super::menu;
use super::options::{self, Options};
use super::palette::Palette;
use super::preview::PreviewPanel;
use super::sidebar::Sidebar;
use super::toolbar::{self, ToolStrip};
use super::{AdjustKind, Msg, PaintCanvas};
use crate::machine::Machine;
use crate::model::{Pixel, Side, Tool};

/// The menu bar's design height.
const MENU_HEIGHT: Dip = Dip(30.0);
/// The options bar's design height.
const OPTIONS_HEIGHT: Dip = Dip(36.0);
/// The right column's design width: eight 18 px swatches and their margins.
const COLORS_WIDTH: Dip = Dip(160.0);

// xui gap: G12 — the runtime owns the app and there is no public handle to it
// after `render_with`, so a test reads this mirror instead.

/// A read-only mirror of the app's state, updated after every message.
///
/// A host passes one with [`Setup::with_observer`](super::Setup::with_observer)
/// to drive, say, its own window title, and a test uses it to read the model
/// without reaching into the widgets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observer {
    /// The active tool.
    pub tool: Tool,
    /// The brush diameter.
    pub size: u32,
    /// The primary colour.
    pub primary: Pixel,
    /// The secondary colour.
    pub secondary: Pixel,
    /// Whether undo is available.
    pub can_undo: bool,
    /// Whether redo is available.
    pub can_redo: bool,
    /// The cursor in canvas pixels, if it is over the canvas.
    pub cursor: Option<(i32, i32)>,
    /// Whether a drag is in progress.
    pub dragging: bool,
    /// The zoom in whole percent.
    pub zoom_percent: u32,
    /// How far the picture is scrolled, in view pixels.
    pub view_origin: (i32, i32),
    /// The colour the editor is changing, while it is open.
    pub editing: Option<Side>,
    /// The selection's `(x, y, width, height)`, if there is one.
    pub selection: Option<(i32, i32, u32, u32)>,
    /// Whether lifted or pasted pixels are waiting to be placed.
    pub floating: bool,
    /// Whether a text block is being edited.
    pub text_editing: bool,
    /// Each layer's name, visibility and opacity, bottom layer first.
    pub layers: Vec<(String, bool, u8)>,
    /// The active layer's index.
    pub active_layer: usize,
    /// How many edits are applied, and how many in all (applied plus undone).
    pub history: (usize, usize),
    /// Whether Layer Properties is open.
    pub props_open: bool,
    /// The window title (`name.ext* - Paint`).
    pub title: String,
    /// Whether the picture has unsaved changes.
    pub dirty: bool,
    /// The five status-bar parts: position, size, tool, message, zoom.
    pub status: [String; 5],
}

impl Default for Observer {
    fn default() -> Observer {
        Observer {
            tool: Tool::Pencil,
            size: 1,
            primary: [0, 0, 0, 255],
            secondary: [255, 255, 255, 255],
            can_undo: false,
            can_redo: false,
            cursor: None,
            dragging: false,
            zoom_percent: 100,
            view_origin: (0, 0),
            editing: None,
            selection: None,
            floating: false,
            text_editing: false,
            layers: Vec::new(),
            active_layer: 0,
            history: (0, 0),
            props_open: false,
            title: String::new(),
            dirty: false,
            status: Default::default(),
        }
    }
}

/// The window's widgets, created by [`mount`].
pub(super) struct Widgets {
    pub menu: Rc<Menu<Msg>>,
    pub options: Options,
    pub canvas: Rc<PaintCanvas>,
    pub toolbar: Rc<ToolStrip>,
    pub palette: Rc<Palette>,
    pub editor: ColorEditor,
    pub props: LayerPropsDialog,
    pub frames: Frames,
    pub sidebar: Sidebar,
    pub preview: PreviewPanel,
    pub status: Rc<StatusBar<Msg>>,
}

/// Builds the window: the menu bar and the options bar across the top, the tool
/// grid, the canvas (with the colour editor stacked over it) and the Colors
/// panel in the middle, the status bar along the bottom.
///
/// `families` are the fonts of the Text tool's rasterizer, `None` without one;
/// `machines` are the host's, to choose the finished colours of, and
/// `move_label` what the View menu calls moving the editor elsewhere.
pub(super) fn mount(
    ui: &Ui<Msg>,
    families: Option<Vec<String>>,
    machines: &[Rc<dyn Machine>],
    move_label: Option<&'static str>,
) -> Result<Widgets> {
    let has_text = families.is_some();
    let (menu_handle, canvas, toolbar, palette, status) = (
        Handle::new(),
        Handle::new(),
        Handle::new(),
        Handle::new(),
        Handle::new(),
    );
    let options = Options::new(families.unwrap_or_default());
    let editor = ColorEditor::new();
    let props = LayerPropsDialog::new();
    let frames = Frames::new();
    let [resize, canvas_size, palettes] = frames.over_canvas();
    let machines: Vec<String> = machines.iter().map(|machine| machine.name()).collect();
    let sidebar = Sidebar::new(machines);
    let preview = PreviewPanel::new();
    ui.root(
        column().children((
            menu::bar(move_label).bind(&menu_handle).height(MENU_HEIGHT),
            options::row(&options).fixed(OPTIONS_HEIGHT),
            row()
                .children((
                    build(move |ui| ToolStrip::new(ui, has_text))
                        .bind(&toolbar)
                        .width(toolbar::WIDTH),
                    stack()
                        .children((
                            // The adjustment strips sit under the canvas so the
                            // picture stays in view for the preview.
                            column().children((
                                build(PaintCanvas::new).bind(&canvas).fill(1),
                                frames
                                    .brightness
                                    .layout()
                                    .fixed(AdjustKind::BrightnessContrast.height()),
                                frames
                                    .hue
                                    .layout()
                                    .fixed(AdjustKind::HueSaturation.height()),
                            )),
                            editor.layout(),
                            props.layout(),
                            resize,
                            canvas_size,
                            palettes,
                        ))
                        .fill(3),
                    preview.layout(),
                    sidebar.layout(&palette).width(COLORS_WIDTH),
                ))
                .fill(1),
            status_bar(&["--", "320 x 240", "Pencil", "", "100%"]).bind(&status),
        )),
    )?;
    editor.hide_initially(ui);
    props.hide_initially(ui);
    frames.hide_initially(ui);
    let canvas = canvas.get();
    preview.attach(ui, &canvas);
    Ok(Widgets {
        menu: menu_handle.get(),
        options,
        canvas,
        toolbar: toolbar.get(),
        palette: palette.get(),
        editor,
        props,
        frames,
        sidebar,
        preview,
        status: status.get(),
    })
}
