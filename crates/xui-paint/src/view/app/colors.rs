//! Colour editing: the editor's open/live/done/cancel flow and the reset.

use xui_core::app::Ui;

use super::{Msg, PaintApp};
use crate::model::{Pixel, Side, WHITE};

/// The primary colour `D` restores.
pub(in crate::view) const DEFAULT_PRIMARY: Pixel = [0, 0, 0, 255];
/// The secondary colour `D` restores.
pub(in crate::view) const DEFAULT_SECONDARY: Pixel = WHITE;

/// Which colour the editor changes.
#[derive(Clone, Debug)]
enum Edited {
    /// The primary or secondary colour, live.
    Side(Side),
    /// A colour of the palette, live.
    Swatch(usize),
    /// These drawn colours, in the whole picture and only once the edit is
    /// kept: each step of a drag through the colours would be a new picture.
    Picture(Vec<[u8; 3]>),
}

/// An edit in progress.
pub(super) struct Editing {
    what: Edited,
    /// The colour when the edit began, for Cancel.
    original: Pixel,
    now: Pixel,
}

impl Editing {
    /// The side being edited, if it is one.
    pub(super) fn side(&self) -> Option<Side> {
        match self.what {
            Edited::Side(side) => Some(side),
            Edited::Swatch(_) | Edited::Picture(_) => None,
        }
    }
}

impl PaintApp {
    /// Opens the editor on `side`'s colour.
    pub(super) fn edit_color(&mut self, ui: &Ui<Msg>, side: Side) {
        let (color, title) = match side {
            Side::Primary => (self.model.primary(), "Edit primary colour"),
            Side::Secondary => (self.model.secondary(), "Edit secondary colour"),
        };
        self.open_editor(ui, Edited::Side(side), color, title);
    }

    /// Opens the editor on the palette's colour at `index`.
    pub(super) fn edit_swatch(&mut self, ui: &Ui<Msg>, index: usize) {
        if let Some(&color) = self.colors.swatches.colors().get(index) {
            let what = Edited::Swatch(index);
            self.open_editor(ui, what, color, "Edit palette colour");
        }
    }

    /// Opens the editor on the finished picture's colour at `index`.
    pub(super) fn edit_final(&mut self, ui: &Ui<Msg>, index: usize) {
        let color = self.colors.finished.colors.get(index).cloned();
        if let Some(color) = color {
            let what = Edited::Picture(color.sources);
            self.open_editor(ui, what, color.shown, "Change colour everywhere");
        }
    }

    /// Opens the editor on `color`, remembering it for Cancel. The canvas is
    /// hidden while the editor takes its place.
    fn open_editor(&mut self, ui: &Ui<Msg>, what: Edited, color: Pixel, title: &str) {
        // The palette has only opaque colours.
        let alpha = !matches!(what, Edited::Swatch(_));
        self.editing = Some(Editing {
            what,
            original: color,
            now: color,
        });
        self.canvas.set_visible(false);
        self.editor.open(ui, title, color, alpha);
    }

    /// The editor's panel changed the colour: apply it live, keeping the alpha
    /// the colour has now (the panel is RGB only).
    pub(super) fn color_editing(&mut self, [r, g, b, _]: Pixel) {
        if let Some(editing) = &mut self.editing {
            editing.now = [r, g, b, editing.now[3]];
            self.show_edit();
        }
    }

    /// The alpha slider moved: apply it live.
    pub(super) fn color_alpha(&mut self, alpha: u8) {
        if let Some(editing) = &mut self.editing {
            editing.now[3] = alpha;
            self.editor.set_alpha(alpha);
            self.show_edit();
        }
    }

    /// Gives what is being edited the colour it has now.
    fn show_edit(&mut self) {
        let Some(editing) = &self.editing else {
            return;
        };
        match editing.what {
            Edited::Side(Side::Primary) => self.model.set_primary(editing.now),
            Edited::Side(Side::Secondary) => self.model.set_secondary(editing.now),
            Edited::Swatch(index) => self.colors.swatches.set(index, editing.now),
            Edited::Picture(_) => {}
        }
    }

    /// Closes the editor, keeping the edit or restoring the colour it began
    /// with, and gives the canvas back.
    pub(super) fn close_editor(&mut self, ui: &Ui<Msg>, keep: bool) {
        if !keep {
            if let Some(editing) = &mut self.editing {
                editing.now = editing.original;
            }
            self.show_edit();
        }
        if let Some(editing) = self.editing.take()
            && let Edited::Picture(sources) = &editing.what
            && editing.now != editing.original
        {
            self.recolor(sources, editing.now);
        }
        self.editor.close(ui);
        self.canvas.set_visible(true);
        ui.focus(self.canvas.id());
    }

    /// Restores the default colours.
    pub(super) fn reset_colors(&mut self) {
        self.model.set_primary(DEFAULT_PRIMARY);
        self.model.set_secondary(DEFAULT_SECONDARY);
    }
}
