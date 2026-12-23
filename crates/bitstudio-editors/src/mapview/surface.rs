//! The custom widget behind the canvas and the palette: it paints through a
//! closure and reports pointer events.

use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::backend::{Event, NodeKind, NodeSpec, Painter, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::widget::{Control, Placeable};

use super::pane::Pointer;

pub(super) struct Surface<M: 'static> {
    control: Control<M>,
}

impl<M: 'static> Surface<M> {
    pub(super) fn new(
        ui: &Ui<M>,
        painter: Painter,
        map: impl Fn(Pointer) -> M + 'static,
    ) -> Result<Surface<M>> {
        let mut spec = NodeSpec::new(NodeKind::Custom, Rect::default());
        spec.tab_stop = true;
        let control = Control::new(ui, &spec)?;
        control.set_painter(painter);
        let map = Rc::new(map);
        control.on_events(move |event| pointer(event).map(|pointer| map(pointer)));
        Ok(Surface { control })
    }

    pub(super) fn id(&self) -> WidgetId {
        self.control.id()
    }

    pub(super) fn invalidate(&self) {
        self.control.invalidate();
    }
}

impl<M: 'static> Placeable<M> for Surface<M> {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// It takes whatever its `fill` entry gives it.
    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}

fn pointer(event: &Event) -> Option<Pointer> {
    Some(match *event {
        Event::MouseDown { x, y, button, .. } => Pointer::Down { x, y, button },
        // The second press of a double click.
        Event::MouseDoubleClick { x, y, button, .. } if button != MouseButton::Middle => {
            Pointer::Down { x, y, button }
        }
        Event::MouseMove { x, y, .. } => Pointer::Move { x, y },
        Event::MouseUp { .. } => Pointer::Up,
        Event::MouseWheel {
            delta,
            horizontal,
            x,
            y,
            modifiers,
        } => Pointer::Wheel {
            x,
            y,
            // Backends report a notch as 1 or as 120.
            notch: i32::from(delta.signum()),
            horizontal,
            modifiers,
        },
        Event::MouseLeave => Pointer::Leave,
        Event::CaptureChanged | Event::KillFocus => Pointer::Cancel,
        _ => return None,
    })
}
