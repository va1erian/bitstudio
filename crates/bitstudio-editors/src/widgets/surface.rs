//! The custom widget behind canvases and palettes: it paints through a closure
//! and reports pointer events.

use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::Handle;
use xui_core::backend::{Event, NodeKind, NodeSpec, Painter, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::{Modifiers, MouseButton};
use xui_core::widget::{Control, Placeable};

/// A pointer event on a [`Surface`], in the widget's pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// A button went down.
    Down {
        /// Pixels from the left.
        x: i32,
        /// Pixels from the top.
        y: i32,
        /// Which button.
        button: MouseButton,
        /// The keys held.
        modifiers: Modifiers,
    },
    /// The pointer moved.
    Move {
        /// Pixels from the left.
        x: i32,
        /// Pixels from the top.
        y: i32,
    },
    /// A button came up.
    Up,
    /// The wheel turned: `notch` is 1 away from the user, -1 towards them.
    Wheel {
        /// Pixels from the left.
        x: i32,
        /// Pixels from the top.
        y: i32,
        /// The direction.
        notch: i32,
        /// Whether it is the horizontal wheel.
        horizontal: bool,
        /// The keys held.
        modifiers: Modifiers,
    },
    /// The pointer left the widget.
    Leave,
    /// A drag was interrupted.
    Cancel,
}

/// It paints with a painter of its own, and tells the pointer's events.
pub(crate) struct Surface<M: 'static> {
    control: Control<M>,
}

impl<M: 'static> Surface<M> {
    pub(crate) fn new(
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

    pub(crate) fn id(&self) -> WidgetId {
        self.control.id()
    }

    pub(crate) fn invalidate(&self) {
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
        Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        } => Pointer::Down {
            x,
            y,
            button,
            modifiers,
        },
        // The second press of a double click.
        Event::MouseDoubleClick {
            x,
            y,
            button,
            modifiers,
        } if button != MouseButton::Middle => Pointer::Down {
            x,
            y,
            button,
            modifiers,
        },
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

/// Gives the keyboard and the pointer to the surface that a drag begins on, until it ends.
pub(crate) fn capture<M: 'static>(ui: &Ui<M>, surface: &Handle<Surface<M>>, pointer: Pointer) {
    match pointer {
        Pointer::Down { .. } => {
            if let Some(surface) = surface.try_get() {
                ui.focus(surface.id());
                ui.set_capture(surface.id());
            }
        }
        Pointer::Up => ui.release_capture(),
        _ => {}
    }
}
