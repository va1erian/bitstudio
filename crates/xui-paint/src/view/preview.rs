//! View > Map Preview: a panel beside the canvas with a map to try the
//! picture's tiles on while drawing them.
//!
//! The upper half shows the picture as a sheet of tiles, to pick one or, with a
//! drag, several. The lower half is the map: the left button puts the picked
//! tiles down, the right one empties cells. The map follows the picture as it
//! is drawn, and is not part of it.

mod pane;

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{
    Entry, Handle, Layout, LayoutExt, build, button, column, group, label, row, spacer,
};
use xui_core::icon::Lucide;
use xui_core::layout::Align;
use xui_core::widget::GroupBox;

use self::pane::{Pane, Shared};
use super::{Msg, PaintCanvas};
use crate::model::{Block, Model, TileMap};
use crate::viewport::Viewport;

/// One of the two drawings in the Map Preview panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// The picture, to pick tiles from.
    Sheet,
    /// The map the tiles are put on.
    Map,
}

/// What a button of the Map Preview panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMsg {
    /// Cover the map with the picked tiles.
    Fill,
    /// Empty the map.
    Clear,
    /// Show a drawing one step larger.
    ZoomIn(Grid),
    /// Show a drawing one step smaller.
    ZoomOut(Grid),
}

/// The Map Preview panel.
pub(super) struct PreviewPanel {
    frame: Handle<GroupBox<Msg>>,
    sheet: Handle<Pane>,
    map: Handle<Pane>,
    shared: Rc<RefCell<Shared>>,
}

/// What the panel shows, apart from the panel.
pub(super) struct PreviewView {
    map: TileMap,
    picked: Block,
    sheet_view: Viewport,
    map_view: Viewport,
    open: bool,
}

/// A small icon button of the panel.
fn tool(icon: Lucide, tip: &'static str, msg: PreviewMsg) -> Entry<Msg> {
    button("")
        .icon(icon)
        .tooltip(tip)
        .on_click(Msg::Preview(msg))
        .width(30)
}

/// The line above `grid`: its `name`, then `tools` and the zoom buttons.
fn header(name: &'static str, tools: Vec<Entry<Msg>>, grid: Grid) -> Layout<Msg> {
    let mut line = row()
        .gap(4)
        .align(Align::Center)
        .child(label(name))
        .child(spacer());
    for entry in tools {
        line = line.child(entry);
    }
    line.child(tool(Lucide::ZoomOut, "Zoom out", PreviewMsg::ZoomOut(grid)))
        .child(tool(Lucide::ZoomIn, "Zoom in", PreviewMsg::ZoomIn(grid)))
}

impl PreviewPanel {
    pub(super) fn new() -> PreviewPanel {
        PreviewPanel {
            frame: Handle::new(),
            sheet: Handle::new(),
            map: Handle::new(),
            shared: Rc::default(),
        }
    }

    /// The panel, for the window layout to place beside the canvas.
    pub(super) fn layout(&self) -> Entry<Msg> {
        let pane = |grid| {
            let shared = Rc::clone(&self.shared);
            build(move |ui| Pane::new(ui, grid, shared))
        };
        let map_tools = vec![
            tool(
                Lucide::PaintBucket,
                "Fill the map with the picked tiles",
                PreviewMsg::Fill,
            ),
            tool(Lucide::Trash2, "Clear the map", PreviewMsg::Clear),
        ];
        let content = column().gap(6).padding(8).children((
            header("Tiles", Vec::new(), Grid::Sheet).fixed(28.0),
            pane(Grid::Sheet).bind(&self.sheet).fill(2),
            label("Click or drag: pick").fixed(18.0),
            header("Map", map_tools, Grid::Map).fixed(28.0),
            pane(Grid::Map).bind(&self.map).fill(3),
            label("Click: put, right click: erase").fixed(18.0),
            label("Wheel: scroll, Ctrl+wheel: zoom").fixed(18.0),
        ));
        group("Map preview", content).bind(&self.frame).fill(2)
    }

    /// Shows `canvas`'s picture, and starts out hidden; the app calls it once
    /// after mounting.
    pub(super) fn attach(&self, ui: &Ui<Msg>, canvas: &PaintCanvas) {
        self.shared.borrow_mut().picture = Some(canvas.shared_state());
        ui.set_visible(self.frame.get().id(), false);
    }

    /// Whether the panel is showing.
    pub(super) fn is_open(&self, ui: &Ui<Msg>) -> bool {
        self.frame
            .try_get()
            .is_some_and(|frame| ui.is_visible(frame.id()))
    }

    /// Shows or hides the panel.
    pub(super) fn toggle(&self, ui: &Ui<Msg>) {
        ui.set_visible(self.frame.get().id(), !self.is_open(ui));
        ui.relayout();
    }

    /// What the panel shows, for [`PreviewPanel::resume`].
    pub(super) fn view(&self, ui: &Ui<Msg>) -> PreviewView {
        let shared = self.shared.borrow();
        PreviewView {
            map: shared.map().clone(),
            picked: shared.picked,
            sheet_view: self.sheet.get().viewport(),
            map_view: self.map.get().viewport(),
            open: self.is_open(ui),
        }
    }

    /// Shows what another panel did.
    pub(super) fn resume(&self, ui: &Ui<Msg>, view: PreviewView) {
        {
            let mut shared = self.shared.borrow_mut();
            shared.edit(|map| *map = view.map);
            shared.picked = view.picked;
        }
        self.sheet.get().set_viewport(view.sheet_view);
        self.map.get().set_viewport(view.map_view);
        ui.set_visible(self.frame.get().id(), view.open);
    }

    /// A button of the panel was clicked.
    pub(super) fn apply(&self, msg: PreviewMsg) {
        let mut shared = self.shared.borrow_mut();
        let picked = shared.picked;
        match msg {
            PreviewMsg::Fill => shared.edit(|map| map.fill(picked)),
            PreviewMsg::Clear => shared.edit(TileMap::clear),
            PreviewMsg::ZoomIn(grid) => self.pane(grid).zoom(&shared, Viewport::zoom_in),
            PreviewMsg::ZoomOut(grid) => self.pane(grid).zoom(&shared, Viewport::zoom_out),
        }
    }

    fn pane(&self, grid: Grid) -> Rc<Pane> {
        match grid {
            Grid::Sheet => self.sheet.get(),
            Grid::Map => self.map.get(),
        }
    }

    /// Follows the picture after every message, whatever it changed.
    pub(super) fn sync(&self, model: &Model) {
        {
            let mut shared = self.shared.borrow_mut();
            shared.picked = shared.picked.within(model.document().size());
        }
        self.sheet.get().invalidate();
        self.map.get().invalidate();
    }
}
