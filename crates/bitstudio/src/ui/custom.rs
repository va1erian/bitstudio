//! Custom painted nodes: the dimmed layer behind a form, and what keeps the game's picture
//! from lying over a dialog.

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
        hide_surfaces_under(ui, control.id())?;
        Ok(Canvas(control))
    }
}

/// As far as any window reaches.
const FAR: i32 = 1 << 16;

/// Has the native surfaces of the window, such as the canvas of the game in a page, hidden
/// for as long as `scrim`, the dimmed layer of a dialog, is shown.
///
/// xui draws a dialog below them and hides them only under a popup, so the scrim gets one
/// inside that paints nothing. It is disabled: presses go to the scrim.
pub fn hide_surfaces_under<M: 'static>(ui: &Ui<M>, scrim: WidgetId) -> Result<()> {
    let everywhere = Rect::new(-FAR, -FAR, FAR, FAR);
    let mut spec = NodeSpec::new(NodeKind::Custom, everywhere)
        .popup()
        .contained()
        .steady();
    spec.enabled = false;
    ui.create_child(scrim, &spec)?;
    Ok(())
}

impl<M: 'static> Placeable<M> for Canvas<M> {
    fn id(&self) -> WidgetId {
        self.0.id()
    }

    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}
