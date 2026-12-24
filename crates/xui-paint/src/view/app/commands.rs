//! The commands the menus and shortcuts raise: zoom, the selection commands,
//! the clipboard and the paste flow.

use std::rc::Rc;

use xui_core::app::Ui;

use super::dialogs::PasteSize;
use super::guard::After;
use super::{Msg, PaintApp};
use crate::model::Tool;
use crate::view::Command;
use crate::view::sysclip::SystemClipboard;
use crate::viewport::{GRID_ZOOM, TILE_GRID_ZOOM};

/// Which of the three pastes is waiting for the canvas-size answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PasteKind {
    /// A floating selection on the active layer.
    Float,
    /// A floating selection on a new layer.
    NewLayer,
    /// A new image.
    NewImage,
}

impl PaintApp {
    /// Gives the app the clipboard shared with other programs: each copy is
    /// offered to it, and a paste takes a picture another program copied.
    pub fn set_system_clipboard(&mut self, clipboard: Rc<dyn SystemClipboard>) {
        self.system = Some(clipboard);
    }

    /// Runs a command.
    pub(super) fn run_command(&mut self, ui: &Ui<Msg>, command: Command) {
        match command {
            Command::ZoomIn => self.canvas.zoom_in(),
            Command::ZoomOut => self.canvas.zoom_out(),
            Command::ZoomToWindow => self.canvas.zoom_fit(),
            Command::ActualSize => self.canvas.actual_size(),
            Command::PixelGrid => {
                let on = self.canvas.toggle_grid(|grids| &mut grids.pixels);
                self.grid_toggled("Pixel grid", on, GRID_ZOOM);
            }
            Command::TileGrid => {
                let on = self.canvas.toggle_grid(|grids| &mut grids.tiles);
                self.grid_toggled("Tile grid", on, TILE_GRID_ZOOM);
            }
            Command::TileLayout => self.tiles.toggle(ui, &self.model),
            Command::SelectAll => self.model.select_all(),
            Command::Deselect => self.model.deselect(),
            Command::InvertSelection => self.model.invert_selection(),
            Command::EraseSelection => self.model.erase_selection(),
            Command::FillSelection => {
                let color = self.model.primary();
                self.model.fill_selection(color);
            }
            Command::CropToSelection => {
                let result = self.model.crop_to_selection();
                self.report(result, "Cropped to the selection");
            }
            Command::Cut => {
                let result = self.model.cut();
                self.copied(result, "Cut");
            }
            Command::Copy => {
                let result = self.model.copy(false);
                self.copied(result, "Copied");
            }
            Command::CopyMerged => {
                let result = self.model.copy(true);
                self.copied(result, "Copied merged");
            }
            Command::Paste => self.paste(ui, PasteKind::Float),
            Command::PasteNewLayer => self.paste(ui, PasteKind::NewLayer),
            Command::PasteNewImage => self.paste(ui, PasteKind::NewImage),
            Command::Palettes => self.open_palettes(ui),
            Command::PaletteFromPicture => self.take_palette(),
            Command::DefaultPalette => self.reset_palette(),
            Command::MatchPalette => self.match_palette(),
            Command::ResizeImage => self.open_resize(ui),
            other => {
                let handled = self.layer_command(ui, other) || self.adjust_command(ui, other);
                debug_assert!(handled, "{} does nothing", other.label());
            }
        }
    }

    /// Says that a grid was turned on or off, and from which zoom it shows
    /// when it cannot be seen yet.
    fn grid_toggled(&mut self, name: &str, on: bool, from: f64) {
        self.message = Some(match on {
            false => format!("{name} off"),
            true if self.canvas.viewport().zoom() < from => {
                format!("{name} on, shown from {}%", (from * 100.0) as u32)
            }
            true => format!("{name} on"),
        });
    }

    /// The status message for the outcome of an action.
    fn report(&mut self, result: Result<(), String>, done: &str) {
        self.message = Some(match result {
            Ok(()) => done.to_string(),
            Err(error) => error,
        });
    }

    /// A copy or cut finished: offers the picture to other programs and tells
    /// the user.
    fn copied(&mut self, result: Result<(), String>, done: &str) {
        let shared = result.and_then(|()| {
            self.offer_system()
                .map_err(|error| format!("{done}, but only inside Paint: {error}"))
        });
        self.report(shared, done);
    }

    fn offer_system(&mut self) -> Result<(), String> {
        let (Some(system), Some(clip)) = (&self.system, self.model.clipboard()) else {
            return Ok(());
        };
        let offered = system.offer(clip.bitmap());
        self.outdated = match offered {
            Ok(()) => None,
            // What it holds is older than our copy, so a paste must not take it.
            Err(_) => system.request().ok().flatten(),
        };
        offered
    }

    /// Takes a picture another program copied into the app's own slot, when it
    /// is newer than our last copy.
    fn adopt_system_image(&mut self) -> Result<(), String> {
        let Some(system) = &self.system else {
            return Ok(());
        };
        let Some(picture) = system.request()? else {
            return Ok(());
        };
        let ours = self.model.clipboard().map(|clip| clip.bitmap());
        if ours == Some(&picture) || self.outdated.as_ref() == Some(&picture) {
            return Ok(());
        }
        self.outdated = None;
        self.model.set_clipboard(picture, (0, 0))
    }

    /// Starts a paste, asking first when the picture is larger than the canvas.
    fn paste(&mut self, ui: &Ui<Msg>, kind: PasteKind) {
        if let Err(error) = self.adopt_system_image() {
            self.message = Some(format!("Paste failed: {error}"));
            return;
        }
        let Some(clip) = self.model.clipboard() else {
            self.message = Some("The clipboard has no picture".to_string());
            return;
        };
        let (width, height) = clip.bitmap().size();
        let (doc_w, doc_h) = self.model.document().size();
        if kind == PasteKind::NewImage {
            // It replaces the document, so unsaved changes are asked about.
            self.guard(ui, After::PasteNewImage);
            return;
        }
        if width > doc_w || height > doc_h {
            self.pending_paste = Some(kind);
            if let Err(error) = self.paste_size.show(ui, (width, height), (doc_w, doc_h)) {
                self.pending_paste = None;
                self.message = Some(format!("Paste failed: {error}"));
            }
            return;
        }
        self.finish_paste(kind);
    }

    /// The paste dialog answered: grow the canvas to fit first, or not.
    pub(super) fn paste_sized(&mut self, ui: &Ui<Msg>, size: PasteSize) {
        // A card closes itself on a click or key; an answer that arrives by
        // another route leaves the same state.
        self.paste_size.close();
        ui.focus(self.canvas.id());
        let Some(kind) = self.pending_paste.take() else {
            return;
        };
        if size == PasteSize::Expand
            && let Some(clip) = self.model.clipboard()
        {
            let (width, height) = clip.bitmap().size();
            let (doc_w, doc_h) = self.model.document().size();
            if let Err(error) = self.model.resize(width.max(doc_w), height.max(doc_h)) {
                self.message = Some(format!("Resize failed: {error}"));
                return;
            }
        }
        self.finish_paste(kind);
    }

    pub(super) fn finish_paste(&mut self, kind: PasteKind) {
        let at = self.canvas.view_top_left();
        let result = match kind {
            PasteKind::Float => self.model.paste(at),
            PasteKind::NewLayer => self.model.paste_new_layer(at),
            PasteKind::NewImage => {
                let result = self.model.paste_new_image();
                if result.is_ok() {
                    self.current_path = None;
                    self.cursor = None;
                    // A picture that came from the clipboard has no file.
                    self.saved.forget();
                }
                result
            }
        };
        self.report(result, "Pasted");
    }

    /// The selection and float messages that are not canvas input.
    pub(super) fn selection_msg(&mut self, ui: &Ui<Msg>, msg: Msg) {
        match msg {
            Msg::Nudge(dx, dy) => self.model.nudge(dx, dy),
            Msg::FloatCommit => self.model.commit_float(),
            Msg::FloatCancel => self.model.cancel_float(),
            Msg::SelectMode(mode) => self.model.set_sel_mode(mode),
            Msg::WandTolerance(percent) => self.model.set_wand_tolerance(percent),
            Msg::WandContiguous(contiguous) => self.model.set_wand_contiguous(contiguous),
            Msg::PasteExpand => self.paste_sized(ui, PasteSize::Expand),
            Msg::PasteKeep => self.paste_sized(ui, PasteSize::Keep),
            Msg::PasteCancel => {
                self.paste_size.close();
                ui.focus(self.canvas.id());
                self.pending_paste = None;
            }
            _ => {}
        }
    }

    /// Selects `tool`. (`update` has already ended a stroke in progress, so a
    /// key pressed mid-stroke cannot leave pixels the history never saw.)
    pub(super) fn select_tool(&mut self, tool: Tool) {
        self.model.set_tool(tool);
    }
}
