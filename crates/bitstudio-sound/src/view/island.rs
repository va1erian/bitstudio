//! A part of the layout that takes what it is given.
//!
//! A layout asks what is in it for its natural size several times, also what is
//! hidden, and a container asks what is in it as often again. That is tripled
//! with each container inside another, and half a second is soon reached. A part
//! that fills its place has no use for a natural size, so the questions end
//! here.

use xui_core::app::Ui;
use xui_core::arrange::{Build, Layout, Mounted, build};
use xui_core::backend::{NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::widget::{Control, Placeable};

/// A container that does not say how large its content would like to be.
pub(super) struct Island<M: 'static> {
    /// Destroyed before the container.
    content: Mounted<M>,
    control: Control<M>,
}

impl<M: 'static> Island<M> {
    fn new(ui: &Ui<M>, content: Layout<M>) -> Result<Island<M>> {
        let control = Control::new(ui, &NodeSpec::new(NodeKind::Container, Rect::default()))?;
        let content = ui.mount_in(control.id(), content)?;
        Ok(Island { content, control })
    }
}

/// `content` in an [`Island`], to be given a place with `fill`.
pub(super) fn island<M: 'static>(content: Layout<M>) -> Build<Island<M>, M> {
    build(|ui| Island::new(ui, content))
}

impl<M: 'static> Placeable<M> for Island<M> {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }

    fn placed(&self, _ui: &Ui<M>, _rect: Rect) {
        self.content.relayout();
    }
}
