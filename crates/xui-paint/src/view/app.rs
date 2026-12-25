//! The application: widget construction and the `Msg` -> model glue.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use xui_core::app::{App, Ui};
use xui_core::backend::Result;
use xui_core::widget::{Menu, StatusBar};

use super::LayerStack;
use super::coloredit::ColorEditor;
use super::dialogs::{FlattenPrompt, Frames, UnsavedPrompt};
use super::layerprops::LayerPropsDialog;
use super::layout::{self, Observer};
use super::menu::{self, Checked, Enabled};
use super::options::{Options, step_size};
use super::palette::Palette;
use super::preview::PreviewPanel;
use super::sidebar::Sidebar;
use super::sysclip::SystemClipboard;
use super::toolbar::ToolStrip;
use super::{Hint, Msg, PaintCanvas};
use crate::model::{Bitmap, Format, LayerProps, Model, Side};
use crate::storage::Storage;

use crate::{DEFAULT_HEIGHT, DEFAULT_WIDTH};

/// The size of the text block drag handle on screen, in pixels at 96 dpi.
const HANDLE_SCREEN_PX: f64 = 10.0;

mod adjust;
mod canvas_msgs;
mod colors;
mod commands;
mod dialogs;
mod doc_io;
mod files;
mod guard;
mod image_dialogs;
mod keys;
mod layers;
mod modal;
mod palette;
mod report;
mod save_flow;
mod saved;
mod session;
mod setup;
mod status;

use canvas_msgs::{ZoomDrag, keeps_text, returns_focus};
use colors::Editing;
pub(super) use colors::{DEFAULT_PRIMARY, DEFAULT_SECONDARY};
use commands::PasteKind;
use dialogs::{FileDialogs, PasteSizePrompt};
use guard::After;
use palette::ColorWork;
pub use report::Report;
use report::Reporter;
use saved::Saved;
pub use session::Session;
pub use setup::Setup;

/// The paint application.
pub struct PaintApp {
    model: Model,
    menu: Rc<Menu<Msg>>,
    options: Options,
    canvas: Rc<PaintCanvas>,
    toolbar: Rc<ToolStrip>,
    palette: Rc<Palette>,
    editor: ColorEditor,
    props: LayerPropsDialog,
    sidebar: Sidebar,
    preview: PreviewPanel,
    /// The layer whose properties are being edited and what it had.
    editing_layer: Option<(usize, LayerProps)>,
    status: Rc<StatusBar<Msg>>,
    storage: Rc<dyn Storage>,
    observer: Rc<RefCell<Observer>>,
    cursor: Option<(i32, i32)>,
    message: Option<String>,
    /// What the pointer is on in a panel, explained in the status bar.
    hint: Option<Hint>,
    /// The palette and the finished colours.
    colors: ColorWork,
    /// The colour being edited.
    editing: Option<Editing>,
    /// Whether a dialog, the editor or a menu has the keyboard; the window's key
    /// hook reads it so shortcuts stay out of their way.
    modal: Rc<Cell<bool>>,
    /// The Open/Save As pickers; `None` keeps the path-less Save/Open.
    files: Option<FileDialogs>,
    frames: Frames,
    unsaved: UnsavedPrompt,
    flatten_prompt: FlattenPrompt,
    /// Where the history was when the file (or a fresh start) was last in
    /// step with the picture.
    saved: Saved,
    /// What the unsaved-changes guard is holding back.
    after: Option<After>,
    /// The write the "Flatten image?" card is waiting to confirm.
    pending_save: Option<(PathBuf, Format)>,
    /// Hears about each picture opened or saved, if the host asked.
    reporter: Option<Reporter>,
    /// The file the document was last opened from or saved to.
    current_path: Option<PathBuf>,
    /// The last window title set, so an unchanged one is not re-sent.
    title: String,
    /// Whether the arrow keys, Enter and Esc belong to a move tool or a float.
    float_keys: Rc<Cell<bool>>,
    /// Whether a text block is being edited, so letters are text, not tools.
    typing: Rc<Cell<bool>>,
    /// The Zoom tool drag, while the button is down.
    zoom_drag: Option<ZoomDrag>,
    /// The OK and Cancel messages of the open frame (Image, Adjustments, the
    /// colour editor, Layer Properties).
    frame_keys: Rc<Cell<Option<(Msg, Msg)>>>,
    /// The layers as the open Adjustments strip found them, for its preview.
    adjust_stack: Option<LayerStack>,
    paste_size: PasteSizePrompt,
    /// The paste waiting for the oversized-picture answer.
    pending_paste: Option<PasteKind>,
    /// The clipboard shared with other programs, if the host has one.
    system: Option<Rc<dyn SystemClipboard>>,
    /// What it still held when it refused our last copy, which is newer.
    outdated: Option<Bitmap>,
}

impl PaintApp {
    /// Builds the widgets for `ui` from the host's choices and wires them to a
    /// fresh model. The Open and Save As dialogs need both a file system and a
    /// storage that supports paths ([`Storage::supports_paths`]).
    pub fn build_with(ui: &mut Ui<Msg>, setup: Setup) -> Result<PaintApp> {
        let Setup {
            storage,
            fs,
            observer,
            text,
            palettes,
            machines,
            move_label,
            withheld,
            session,
        } = setup;
        let files = fs
            .filter(|_| storage.supports_paths())
            .map(|fs| FileDialogs::new(ui, fs))
            .transpose()?;
        let families = text.as_ref().map(|t| t.families());
        let layout::Widgets {
            menu,
            options,
            canvas,
            toolbar,
            palette,
            editor,
            props,
            frames,
            sidebar,
            preview,
            status,
        } = layout::mount(ui, families, &machines, move_label)?;
        let modal = Rc::new(Cell::new(false));
        let float_keys = Rc::new(Cell::new(false));
        let typing = Rc::new(Cell::new(false));
        let frame_keys: Rc<Cell<Option<(Msg, Msg)>>> = Rc::new(Cell::new(None));
        keys::install(
            ui,
            &menu,
            // The controls that leave plain keys alone; with the keyboard
            // anywhere else (a number field in the options bar) only
            // commands are claimed.
            [
                canvas.key_owner(),
                toolbar.key_owner(),
                palette.key_owner(),
                sidebar.layers.get().key_owner(),
            ],
            keys::Flags {
                modal: Rc::clone(&modal),
                float_keys: Rc::clone(&float_keys),
                typing: Rc::clone(&typing),
                frame_keys: Rc::clone(&frame_keys),
                has_text: text.is_some(),
                withheld: withheld.clone(),
            },
        );

        let mut model = Model::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        if let Some(text) = text {
            model.set_text_rasterizer(text);
        }
        let mut app = PaintApp {
            model,
            menu,
            options,
            canvas,
            toolbar,
            palette,
            editor,
            props,
            sidebar,
            preview,
            editing_layer: None,
            status,
            storage,
            observer,
            cursor: None,
            message: None,
            hint: None,
            colors: ColorWork::new(palettes, machines),
            editing: None,
            modal,
            files,
            frames,
            unsaved: UnsavedPrompt::default(),
            flatten_prompt: FlattenPrompt::default(),
            saved: Saved::default(),
            after: None,
            pending_save: None,
            reporter: None,
            current_path: None,
            title: String::new(),
            float_keys,
            typing,
            zoom_drag: None,
            frame_keys,
            adjust_stack: None,
            paste_size: PasteSizePrompt::default(),
            pending_paste: None,
            system: None,
            outdated: None,
        };
        app.mark_clean();
        // Before anything has shown the empty picture.
        if let Some(session) = session.take() {
            app.resume(ui, session);
        }
        // The window's close button asks like File > Quit does.
        ui.on_close(|| Some(Msg::Quit));
        // Rows that follow the model start as it is.
        menu::init(&app.menu, app.enabled(), &withheld);
        // Shortcuts reach the app through the focused widget's key events on some
        // backends, so the canvas has the keyboard from the start.
        ui.focus(app.canvas.id());
        app.sync(ui);
        Ok(app)
    }

    /// What the menu's live rows depend on.
    fn enabled(&self) -> Enabled {
        Enabled {
            can_undo: self.model.history().can_undo(),
            can_redo: self.model.history().can_redo(),
            selection: self.model.selection().is_some(),
            can_paste: self.model.clipboard().is_some() || self.system.is_some(),
            palettes: self.colors.has_store(),
            layers: self.model.document().layers().len(),
            active: self.model.document().active(),
        }
    }

    /// Which of the menu's checkable rows are on.
    fn checked(&self, ui: &Ui<Msg>) -> Checked {
        let grids = self.canvas.grids();
        Checked {
            pixel_grid: grids.pixels,
            tile_grid: grids.tiles,
            map_preview: self.preview.is_open(ui),
        }
    }

    /// The drawing model.
    pub fn model(&self) -> &Model {
        &self.model
    }

    /// The canvas widget.
    pub fn canvas(&self) -> &PaintCanvas {
        &self.canvas
    }

    /// The menu bar.
    pub fn menu(&self) -> Rc<Menu<Msg>> {
        Rc::clone(&self.menu)
    }

    /// Rebuilds the painter state, tool grid, menu, options bar and status bar
    /// from the model.
    fn sync(&mut self, ui: &Ui<Msg>) {
        // The text handle keeps its size on screen at every zoom.
        let zoom = self.canvas.viewport().zoom();
        let handle = crate::viewport::scaled(HANDLE_SCREEN_PX, ui.dpi());
        self.model.set_text_handle_px((handle / zoom).ceil() as u32);
        self.canvas.sync(&self.model);
        self.toolbar.sync(&self.model);
        self.palette.sync(
            ui,
            self.model.primary(),
            self.model.secondary(),
            &self.colors.swatches,
        );
        self.count_colors();
        self.sidebar.sync_finished(ui, &self.colors.finished);
        self.options.sync(ui, &self.model);
        self.sidebar.sync(ui, &self.model);
        self.preview.sync(&self.model);
        menu::sync(&self.menu, self.enabled(), self.checked(ui));
        self.modal.set(self.modal_open(ui));
        self.frame_keys.set(self.frame_msgs(ui));
        self.float_keys
            .set(self.model.tool().is_move() || self.model.is_floating());
        self.typing.set(self.model.is_editing_text());
        if let Some(notice) = self.model.take_notice() {
            self.message = Some(notice);
        }
        self.refresh_status();
    }
}

impl App for PaintApp {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ui: &mut Ui<Msg>) {
        // A dialog (or the colour editor) is modal: only its own results and a
        // focus-loss cancel pass.
        let passes = modal::passes(&msg);
        if matches!(msg, Msg::Quit | Msg::Move) && self.modal_open(ui) {
            // The window's close button reaches past whatever is open: that
            // is cancelled, then the unsaved-changes guard asks as usual.
            self.dismiss_modal(ui);
        } else if !passes && self.modal_open(ui) {
            return;
        }
        // Anything but canvas input ends a stroke in progress (Esc takes a
        // Move Selection drag back), and keeps a text block as pixels unless
        // the message is about the block.
        if !matches!(msg, Msg::Canvas(_)) && self.model.is_dragging() {
            if msg == Msg::FloatCancel {
                self.abort_drag();
            } else {
                self.model.end();
            }
        }
        if self.model.is_editing_text() && !keeps_text(&msg) {
            self.model.commit_text();
        }
        match msg {
            Msg::Tool(tool) => self.select_tool(tool),
            Msg::CycleTool(group) => self.select_tool(group.next(self.model.tool())),
            Msg::Size(size) => self.model.set_size(size),
            Msg::Opt(opt) => opt.apply(&mut self.model, self.options.families()),
            Msg::SizeStep(steps) => self.model.set_size(step_size(self.model.size(), steps)),
            Msg::Palette { color, side } => match side {
                Side::Primary => self.model.set_primary(color),
                Side::Secondary => self.model.set_secondary(color),
            },
            Msg::SwapColors => self.model.swap_colors(),
            Msg::ResetColors => self.reset_colors(),
            Msg::Hint(hint) => self.hint = hint,
            Msg::EditColor(side) => self.edit_color(ui, side),
            Msg::EditSwatch(index) => self.edit_swatch(ui, index),
            Msg::EditFinal(index) => self.edit_final(ui, index),
            Msg::AddSwatch => self.add_swatch(),
            Msg::RemoveSwatch(index) => self.colors.swatches.remove(index),
            Msg::Machine(index) => self.set_machine(index),
            Msg::Palettes(msg) => self.palettes_msg(ui, msg),
            Msg::ColorEditing(color) => self.color_editing(color),
            Msg::ColorAlpha(alpha) => self.color_alpha(alpha),
            Msg::PropsChanged => self.props_changed(),
            Msg::PropsOk => self.close_props(ui, true),
            Msg::PropsCancel => self.close_props(ui, false),
            Msg::LayerSelect(_) | Msg::LayerEye(_) | Msg::LayerProps(_) => {
                self.layer_msg(ui, msg);
            }
            Msg::HistoryToggle => self.sidebar.toggle(ui),
            Msg::HistoryJump(applied) => self.history_jump(applied),
            Msg::ColorDone => self.close_editor(ui, true),
            Msg::ColorCancel => self.close_editor(ui, false),
            Msg::Undo => {
                // The menu cannot relabel a row ("Undo Paintbrush"), so the
                // status bar names what was undone.
                let name = self.model.history().undo_name().map(str::to_owned);
                self.model.undo();
                self.message = name.map(|name| format!("Undid {name}"));
            }
            Msg::Redo => {
                let name = self.model.history().redo_name().map(str::to_owned);
                self.model.redo();
                self.message = name.map(|name| format!("Redid {name}"));
            }
            Msg::Clear => self.message = self.model.clear().err(),
            Msg::New => self.guard(ui, After::New),
            Msg::NewTransparent => self.guard(ui, After::NewTransparent),
            Msg::Unsaved(action) => self.unsaved_answer(ui, action),
            Msg::Flatten(action) => self.flatten_answer(ui, action),
            Msg::Save => self.save_requested(ui),
            Msg::SaveAs => self.save_as_requested(),
            Msg::Open => self.guard(ui, After::Open),
            Msg::Quit => self.guard(ui, After::Quit),
            // The host's to do, with `leave`.
            Msg::Move => {}
            Msg::Command(command) => self.run_command(ui, command),
            Msg::Preview(msg) => self.preview.apply(msg),
            Msg::OpenStartup => self.open_startup(),
            Msg::OpenChosen => self.open_chosen(ui),
            Msg::SaveChosen => self.save_chosen(ui),
            Msg::CanvasSizeAsk => self.open_canvas_size(ui),
            Msg::Resize(msg) => self.resize_msg(ui, msg),
            Msg::CanvasSize(msg) => self.canvas_size_msg(ui, msg),
            Msg::Adjust(kind, msg) => self.adjust_msg(ui, kind, msg),
            Msg::DialogClosed => {
                // A cancelled picker or card also cancels what it was for.
                self.after = None;
                ui.focus(self.canvas.id());
            }
            Msg::Nudge(..)
            | Msg::FloatCommit
            | Msg::FloatCancel
            | Msg::SelectMode(_)
            | Msg::WandTolerance(_)
            | Msg::WandContiguous(_)
            | Msg::PasteExpand
            | Msg::PasteKeep
            | Msg::PasteCancel => self.selection_msg(ui, msg),
            Msg::FrameEnter => ui.emit(Msg::FrameEnterOk),
            Msg::FrameEnterOk => {
                if let Some((ok, _)) = self.frame_msgs(ui) {
                    self.update(ok, ui);
                }
            }
            Msg::Canvas(canvas) => self.canvas_msg(canvas),
        }
        self.saved.observe(
            self.model.history(),
            matches!(msg, Msg::Undo | Msg::Redo | Msg::HistoryJump(_)),
            saved::selection_step(&msg, self.model.tool()),
        );
        // A control that took the keyboard gives it back, so the next key is
        // still text.
        if self.model.is_editing_text() && returns_focus(&msg) {
            ui.focus(self.canvas.id());
        }
        self.sync(ui);
        if self.title != self.title() {
            self.title = self.title();
            ui.set_window_title(&self.title);
        }
    }
}
