//! Palette > Palettes: the palettes the host keeps, to load one or to keep the
//! current one under a name.

use std::cell::RefCell;

use xui_core::app::Ui;
use xui_core::arrange::{
    GroupBuild, Handle, Layout, LayoutExt, button, column, edit, group, label, list, row,
};
use xui_core::layout::Align;
use xui_core::widget::{Edit, GroupBox, HasText, Label, ListView};

use super::ROW;
use crate::view::Msg;

/// A message from the Palettes dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PalettesMsg {
    /// A listed palette was selected.
    Picked(usize),
    /// The name was typed in.
    Named,
    /// Enter: load the named palette if it is listed, else save under it.
    Enter,
    /// Load the named palette.
    Load,
    /// Save the current palette under the name.
    Save,
    /// Close the dialog.
    Cancel,
}

/// The Palettes dialog's widgets.
pub(in crate::view) struct PalettesDialog {
    frame: Handle<GroupBox<Msg>>,
    list: Handle<ListView<Msg>>,
    name: Handle<Edit<Msg>>,
    note: Handle<Label<Msg>>,
    names: RefCell<Vec<String>>,
    /// The name the user was told is taken; saving under it again replaces it.
    replacing: RefCell<Option<String>>,
}

impl PalettesDialog {
    pub(in crate::view) fn new() -> PalettesDialog {
        PalettesDialog {
            frame: Handle::new(),
            list: Handle::new(),
            name: Handle::new(),
            note: Handle::new(),
            names: RefCell::default(),
            replacing: RefCell::default(),
        }
    }

    /// The frame and its content, for the layout to place over the canvas.
    pub(in crate::view) fn layout(&self) -> GroupBuild<Msg> {
        let press = |text: &str, msg| button(text).on_click(Msg::Palettes(msg));
        let content: Layout<Msg> = column().gap(8).padding(10).children((
            label("Palettes and pictures to take colours from:").fixed(ROW - 8.0),
            list()
                .on_select(|index| Msg::Palettes(PalettesMsg::Picked(index)))
                .on_activate(|_| Msg::Palettes(PalettesMsg::Load))
                .bind(&self.list)
                .fill(1),
            row()
                .gap(8)
                .align(Align::Center)
                .children((
                    label("Name:").width(50),
                    edit()
                        .on_change(|_| Msg::Palettes(PalettesMsg::Named))
                        .bind(&self.name)
                        .fill(1),
                ))
                .fixed(ROW),
            label("").bind(&self.note).fixed(ROW - 8.0),
            row()
                .gap(8)
                .align(Align::Center)
                .children((
                    label("").fill(1),
                    press("Load", PalettesMsg::Load).primary().width(80),
                    press("Save", PalettesMsg::Save).width(80),
                    press("Cancel", PalettesMsg::Cancel).width(80),
                ))
                .fixed(34.0),
        ));
        group("Palettes", content).bind(&self.frame)
    }

    /// Whether the dialog is showing.
    pub(in crate::view) fn is_open(&self, ui: &Ui<Msg>) -> bool {
        self.frame
            .try_get()
            .is_some_and(|frame| ui.is_visible(frame.id()))
    }

    /// Shows the dialog with the palettes called `names`.
    pub(in crate::view) fn open(&self, ui: &Ui<Msg>, names: Vec<String>) {
        let rows: Vec<&str> = names.iter().map(String::as_str).collect();
        self.list.get().set_items(&rows);
        self.list.get().select(None);
        *self.names.borrow_mut() = names;
        self.name.get().set_text("");
        self.edited();
        ui.set_visible(self.frame.get().id(), true);
        ui.relayout();
        self.name.get().focus();
    }

    /// Hides the dialog.
    pub(in crate::view) fn close(&self, ui: &Ui<Msg>) {
        ui.set_visible(self.frame.get().id(), false);
    }

    /// Puts the name of the row at `index` in the name field.
    pub(in crate::view) fn pick(&self, index: usize) {
        if let Some(name) = self.names.borrow().get(index) {
            self.name.get().set_text(name);
        }
        self.edited();
    }

    /// The name changed, so what was said about the last one is over.
    pub(in crate::view) fn edited(&self) {
        *self.replacing.borrow_mut() = None;
        self.note("");
    }

    /// Shows `text` under the name.
    pub(in crate::view) fn note(&self, text: &str) {
        self.note.get().set_text(text);
    }

    /// The name typed or picked.
    pub(in crate::view) fn name(&self) -> String {
        self.name.get().text().trim().to_string()
    }

    /// Whether there is a palette with exactly this name.
    pub(in crate::view) fn lists(&self, name: &str) -> bool {
        self.names.borrow().iter().any(|listed| listed == name)
    }

    /// Whether the user, having been told, asks for `name` once more; the first
    /// time it is remembered.
    pub(in crate::view) fn confirms(&self, name: &str) -> bool {
        let told = self.replacing.replace(Some(name.to_string()));
        told.as_deref() == Some(name)
    }
}
