//! The editors with the problems and the console below them.

use super::msg::Msg;
use std::cell::Cell;
use xui::arrange::{Handle, Layout, LayoutExt, Mounted, column, split};
use xui::backend::{NodeKind, NodeSpec, Result, WidgetId};
use xui::geometry::{Rect, Size};
use xui::layout::Constraints;
use xui::units::Px;
use xui::widget::{Control, Placeable, Split};
use xui::{Dip, Ui};

/// The least height the user can give the editors and the part below.
const LEAST: (Dip, Dip) = (Dip(120.0), Dip(80.0));
/// How high the part below is until the user moves the divider, where there is room.
const BELOW: f32 = 200.0;
/// What the editors get before the part below is higher than its least.
const EDITORS_FIRST: f32 = 320.0;

/// Two parts with a divider between them, of which the lower one keeps its height. The upper
/// part of a [`Split`] does, so its divider is put in place whenever the height changes.
pub struct Center {
    /// First, so that the widgets go before the node they are in.
    parts: Mounted<Msg>,
    node: Control<Msg>,
    split: Handle<Split<Msg>>,
    /// The height of both parts together, as last laid out.
    height: Cell<f32>,
    /// The height of the lower part, once the user has moved the divider.
    chosen: Cell<Option<f32>>,
}

impl Center {
    pub(super) fn new(ui: &Ui<Msg>, editors: Layout<Msg>, below: Layout<Msg>) -> Result<Center> {
        let split_handle = Handle::new();
        let parts = split(editors, below)
            .stacked()
            .min(LEAST.0, LEAST.1)
            .on_moved(|_| Msg::DividerMoved)
            .bind(&split_handle);
        let node = Control::new(ui, &NodeSpec::new(NodeKind::Container, Rect::default()))?;
        let parts = ui.mount_in(node.id(), column().child(parts.fill(1)))?;
        Ok(Center {
            parts,
            node,
            split: split_handle,
            height: Cell::new(0.0),
            chosen: Cell::new(None),
        })
    }

    /// How high the editors are.
    pub(super) fn editors_height(&self) -> f32 {
        self.split.get().position().value()
    }

    /// The user moved the divider: the part below keeps the height it has now.
    pub(super) fn keep_below(&self) {
        let below = self.height.get() - self.editors_height();
        self.chosen.set(Some(below));
    }

    /// Puts the divider where it was at first.
    pub(super) fn reset(&self) {
        self.chosen.set(None);
        self.arrange();
    }

    fn arrange(&self) {
        let height = self.height.get();
        let below = below(height, self.chosen.get());
        self.split.get().set_position(Dip(height - below));
    }
}

/// How much of `height` the part below gets, the divider included. The split sees to it that
/// both parts have their least.
fn below(height: f32, chosen: Option<f32>) -> f32 {
    let spare = height - EDITORS_FIRST;
    chosen.unwrap_or_else(|| BELOW.min(spare).max(LEAST.1.value()))
}

impl Placeable<Msg> for Center {
    fn id(&self) -> WidgetId {
        self.node.id()
    }

    fn measure(&self, _ui: &Ui<Msg>, _constraints: Constraints) -> Size {
        self.parts.preferred_size()
    }

    fn placed(&self, ui: &Ui<Msg>, rect: Rect) {
        self.height.set(Px(rect.height()).to_dip(ui.dpi()).value());
        // First, so that no part is ever laid out with a height that it does not keep.
        self.arrange();
        self.parts.relayout();
    }
}

#[cfg(test)]
mod tests {
    use super::below;

    #[test]
    fn the_part_below_gives_way_in_a_low_window_unless_its_height_was_chosen() {
        assert_eq!(below(1400.0, None), 200.0);
        assert_eq!(below(450.0, None), 130.0);
        assert_eq!(below(300.0, None), 80.0);
        assert_eq!(below(1400.0, Some(700.0)), 700.0);
        assert_eq!(below(450.0, Some(300.0)), 300.0);
    }
}
