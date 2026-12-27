//! A part of the side panel that is shown or hidden as a whole.

use xui_core::app::Ui;
use xui_core::arrange::{Build, Layout, Mounted, build};
use xui_core::backend::{NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::widget::{Control, Placeable};

/// It holds a layout of its own.
pub(crate) struct Part<M: 'static> {
    /// Destroyed before the container.
    content: Mounted<M>,
    control: Control<M>,
}

impl<M: 'static> Part<M> {
    fn new(ui: &Ui<M>, content: Layout<M>) -> Result<Part<M>> {
        let control = Control::new(ui, &NodeSpec::new(NodeKind::Container, Rect::default()))?;
        let content = ui.mount_in(control.id(), content)?;
        Ok(Part { content, control })
    }

    pub(crate) fn show(&self, ui: &Ui<M>, shown: bool) {
        ui.set_visible(self.control.id(), shown);
    }
}

/// `content` in a [`Part`], to be given a place with `fill`.
pub(crate) fn part<M: 'static>(content: Layout<M>) -> Build<Part<M>, M> {
    build(|ui| Part::new(ui, content))
}

impl<M: 'static> Placeable<M> for Part<M> {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// It takes whatever its `fill` entry gives it.
    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }

    fn placed(&self, _ui: &Ui<M>, _rect: Rect) {
        self.content.relayout();
    }
}
