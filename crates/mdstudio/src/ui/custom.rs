//! Custom painted nodes: the dimmed layer behind a form.

use std::rc::Rc;
use xui::Ui;
use xui::backend::Result;
use xui::backend::{NodeKind, NodeSpec, WidgetId};
use xui::geometry::{Rect, Size};
use xui::layout::Constraints;
use xui::widget::{Control, Placeable};

/// A node that only paints, filling whatever a layout gives it.
pub struct Canvas<M: 'static>(pub Control<M>);

impl<M: 'static> Canvas<M> {
    /// A translucent layer that also keeps the pointer off what is below.
    pub fn scrim(ui: &Ui<M>) -> Result<Canvas<M>> {
        let spec = NodeSpec::new(NodeKind::Custom, Rect::default()).steady();
        let control = Control::new(ui, &spec)?;
        let theme = ui.theme_handle();
        control.set_painter(Rc::new(move |canvas| {
            let bounds = canvas.bounds();
            canvas.fill_rect_rgba(bounds, theme.get().scrim);
        }));
        Ok(Canvas(control))
    }
}

impl<M: 'static> Placeable<M> for Canvas<M> {
    fn id(&self) -> WidgetId {
        self.0.id()
    }

    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}
