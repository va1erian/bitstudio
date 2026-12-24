//! View > Tile Layout: a panel beside the canvas that shows the picture's tiles
//! laid out next to each other, to check that edges meet and patterns repeat.
//!
//! It opens with the picture (or the selection) repeated all over. The left
//! button puts down the tiles of the selection, or else the tile last pressed
//! on the canvas; the right button takes a tile away. Cells follow the picture
//! as it is drawn, and none of this is part of the picture.

mod node;

use xui_core::app::Ui;
use xui_core::arrange::{Entry, Handle, LayoutExt, build, button, column, group, label, row};
use xui_core::icon::Lucide;
use xui_core::layout::Align;
use xui_core::widget::GroupBox;

use self::node::{Layout, TilesNode};
use super::{Msg, PaintCanvas};
use crate::model::{Block, Model, Rect};

/// What a button of the Tile Layout panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TilesMsg {
    /// Cover the layout with the selection, or the whole picture.
    Repeat,
    /// Empty the layout.
    Clear,
    /// Show the layout larger.
    ZoomIn,
    /// Show the layout smaller.
    ZoomOut,
}

/// The Tile Layout panel.
pub(super) struct TilesPanel {
    frame: Handle<GroupBox<Msg>>,
    node: Handle<TilesNode>,
    /// The picture pixel last pressed on the canvas: its tile is the one put
    /// down when nothing is selected.
    pressed: (i32, i32),
    /// Whether the panel has been open, so that it fills only the first time.
    filled: bool,
}

/// A small icon button of the panel.
fn tool(icon: Lucide, tip: &'static str, msg: TilesMsg) -> Entry<Msg> {
    button("")
        .icon(icon)
        .tooltip(tip)
        .on_click(Msg::Tiles(msg))
        .width(30)
}

/// What the panel shows, apart from the panel.
pub(super) struct TilesView {
    layout: Layout,
    pressed: (i32, i32),
    filled: bool,
    open: bool,
}

impl TilesPanel {
    pub(super) fn new() -> TilesPanel {
        TilesPanel {
            frame: Handle::new(),
            node: Handle::new(),
            pressed: (0, 0),
            filled: false,
        }
    }

    /// The panel, for the window layout to place beside the canvas.
    pub(super) fn layout(&self) -> Entry<Msg> {
        let buttons = row().gap(4).align(Align::Center).children((
            tool(
                Lucide::Grid3x3,
                "Repeat the selection, or the picture",
                TilesMsg::Repeat,
            ),
            tool(Lucide::Trash2, "Clear the layout", TilesMsg::Clear),
            tool(Lucide::ZoomOut, "Zoom out", TilesMsg::ZoomOut),
            tool(Lucide::ZoomIn, "Zoom in", TilesMsg::ZoomIn),
        ));
        let content = column().gap(6).padding(8).children((
            buttons.fixed(28.0),
            build(TilesNode::new).bind(&self.node).fill(1),
            label("Click: put tiles").fixed(18.0),
            label("Right click: remove").fixed(18.0),
        ));
        group("Tile layout", content).bind(&self.frame).fill(1)
    }

    /// Shows `canvas`'s picture, and starts out hidden; the app calls it once
    /// after mounting.
    pub(super) fn attach(&self, ui: &Ui<Msg>, canvas: &PaintCanvas) {
        self.node.get().attach(canvas);
        ui.set_visible(self.frame.get().id(), false);
    }

    /// Whether the panel is showing.
    pub(super) fn is_open(&self, ui: &Ui<Msg>) -> bool {
        self.frame
            .try_get()
            .is_some_and(|frame| ui.is_visible(frame.id()))
    }

    /// Shows or hides the panel.
    pub(super) fn toggle(&mut self, ui: &Ui<Msg>, model: &Model) {
        let open = !self.is_open(ui);
        ui.set_visible(self.frame.get().id(), open);
        ui.relayout();
        if open && !std::mem::replace(&mut self.filled, true) {
            self.apply(TilesMsg::Repeat, model);
        }
    }

    /// What the panel shows, for [`TilesPanel::resume`].
    pub(super) fn view(&self, ui: &Ui<Msg>) -> TilesView {
        TilesView {
            layout: self.node.get().layout(),
            pressed: self.pressed,
            filled: self.filled,
            open: self.is_open(ui),
        }
    }

    /// Shows what another panel did.
    pub(super) fn resume(&mut self, ui: &Ui<Msg>, view: TilesView) {
        self.node.get().set_layout(view.layout);
        self.pressed = view.pressed;
        self.filled = view.filled;
        ui.set_visible(self.frame.get().id(), view.open);
    }

    /// A button of the panel was clicked.
    pub(super) fn apply(&self, msg: TilesMsg, model: &Model) {
        let node = self.node.get();
        match msg {
            TilesMsg::Repeat => {
                let whole = || model.document().bounds();
                node.repeat(Block::around(selected(model).unwrap_or_else(whole)));
            }
            TilesMsg::Clear => node.clear(),
            TilesMsg::ZoomIn => node.zoom_by(1),
            TilesMsg::ZoomOut => node.zoom_by(-1),
        }
    }

    /// The canvas was pressed at picture pixel `at`.
    pub(super) fn pressed(&mut self, at: (i32, i32)) {
        self.pressed = at;
    }

    /// Follows the model: which tiles a press puts down, and the picture.
    pub(super) fn sync(&self, model: &Model) {
        let one = Rect::new(self.pressed.0, self.pressed.1, 1, 1);
        let block = Block::around(selected(model).unwrap_or(one));
        self.node.get().sync(block);
    }
}

fn selected(model: &Model) -> Option<Rect> {
    model.selection().map(|selection| selection.bounds())
}
