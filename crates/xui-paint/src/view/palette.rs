//! The Colors panel: the primary/secondary pair with swap and reset, and the
//! palette, which the user can change.
//!
//! `ColorPicker` reports only a chosen [`Color`](xui_core::Color) and ignores
//! which button was used, so this custom node maps left/right clicks on a swatch
//! to the primary/secondary colour. A left click on the primary or secondary
//! swatch asks to edit it ([`Msg::EditColor`]), and so does a double click on a
//! palette colour ([`Msg::EditSwatch`]); the editor is [`super::coloredit`].
//! Ctrl+click takes a colour out of the palette.

mod geometry;
mod paint;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::backend::{Event, NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Point, Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::widget::{Control, Placeable};

use self::geometry::{Geometry, Hit};
pub(super) use self::paint::fill_swatch;
use super::app::{DEFAULT_PRIMARY, DEFAULT_SECONDARY};
use super::{Command, Hint, KeyOwner, Msg};
use crate::model::{Pixel, Side, Swatches};

/// The panel's shared state.
struct State {
    bounds: Cell<Rect>,
    dpi: Cell<u32>,
    primary: Cell<Pixel>,
    secondary: Cell<Pixel>,
    swatches: RefCell<Swatches>,
    hover: Cell<Option<Hit>>,
}

impl State {
    fn geometry(&self) -> Geometry {
        Geometry {
            bounds: self.bounds.get(),
            dpi: self.dpi.get(),
            colors: self.swatches.borrow().colors().len(),
        }
    }
}

// xui gap: G9 — `ColorPicker` reports only a colour and ignores the button, so
// left/right cannot choose the primary/secondary swatch.
/// The Colors panel node.
pub struct Palette {
    control: Control<Msg>,
    state: Rc<State>,
    keys: KeyOwner,
}

impl Palette {
    /// Creates the panel; the window layout places it.
    pub fn new(ui: &Ui<Msg>) -> Result<Palette> {
        let control = Control::new(
            ui,
            &NodeSpec::new(NodeKind::Custom, Rect::default()).tab_stop(),
        )?;
        let keys = KeyOwner::new(false);
        let state = Rc::new(State {
            bounds: Cell::new(Rect::default()),
            dpi: Cell::new(ui.dpi()),
            primary: Cell::new(DEFAULT_PRIMARY),
            secondary: Cell::new(DEFAULT_SECONDARY),
            swatches: RefCell::default(),
            hover: Cell::new(None),
        });

        {
            let state = Rc::clone(&state);
            let theme = ui.theme_handle();
            control.set_painter(Rc::new(move |canvas| {
                paint::paint(canvas, &state, &theme.get());
            }));
        }
        {
            let state = Rc::clone(&state);
            let ui = ui.clone();
            let id = control.id();
            let keys = keys.clone();
            control.on_events(move |event| {
                keys.follow(event);
                handle(&ui, id, &state, event)
            });
        }

        Ok(Palette {
            control,
            state,
            keys,
        })
    }

    /// Whether the control has the keyboard.
    pub fn key_owner(&self) -> KeyOwner {
        self.keys.clone()
    }

    /// Refreshes the shown primary/secondary colours and the palette.
    pub(super) fn sync(&self, ui: &Ui<Msg>, primary: Pixel, secondary: Pixel, swatches: &Swatches) {
        self.state.primary.set(primary);
        self.state.secondary.set(secondary);
        let height = self.state.geometry().height();
        if *self.state.swatches.borrow() != *swatches {
            *self.state.swatches.borrow_mut() = swatches.clone();
        }
        // More or fewer rows of colours change the room the panel needs.
        if self.state.geometry().height() != height {
            ui.relayout();
        }
        self.control.invalidate();
    }
}

impl Placeable<Msg> for Palette {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// As tall as the header and the colour rows need at the offered width.
    fn measure(&self, _ui: &Ui<Msg>, constraints: Constraints) -> Size {
        let width = constraints.max_width.unwrap_or(i32::MAX / 2);
        let geometry = Geometry {
            bounds: Rect::new(0, 0, width, 0),
            dpi: constraints.dpi,
            ..self.state.geometry()
        };
        Size::new(0, geometry.height())
    }

    /// Hit-testing and the grid follow the placed rect.
    fn placed(&self, ui: &Ui<Msg>, rect: Rect) {
        self.state.bounds.set(rect);
        self.state.dpi.set(ui.dpi());
    }
}

/// The panel's event mapper.
fn handle(ui: &Ui<Msg>, id: WidgetId, state: &Rc<State>, event: &Event) -> Option<Msg> {
    let bounds = state.bounds.get();
    let at = |x: i32, y: i32| Point::new(bounds.left + x, bounds.top + y);
    match event {
        Event::MouseMove { x, y, .. } => {
            let hit = state.geometry().hit(at(*x, *y));
            if state.hover.get() != hit {
                state.hover.set(hit);
                ui.invalidate(id);
                return Some(Msg::Hint(hit.and_then(hint)));
            }
            None
        }
        Event::MouseLeave | Event::CaptureChanged => {
            let had = state.hover.take();
            ui.invalidate(id);
            had.map(|_| Msg::Hint(None))
        }
        Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        } => {
            let side = match button {
                MouseButton::Left => Side::Primary,
                MouseButton::Right => Side::Secondary,
                _ => return None,
            };
            match state.geometry().hit(at(*x, *y))? {
                Hit::Color(index) if modifiers.ctrl => Some(Msg::RemoveSwatch(index)),
                Hit::Color(index) => {
                    let color = *state.swatches.borrow().colors().get(index)?;
                    Some(Msg::Palette { color, side })
                }
                button => (side == Side::Primary).then(|| pressed(button)).flatten(),
            }
        }
        Event::MouseDoubleClick {
            x,
            y,
            button: MouseButton::Left,
            modifiers,
        } if !modifiers.ctrl => match state.geometry().hit(at(*x, *y))? {
            Hit::Color(index) => Some(Msg::EditSwatch(index)),
            // Two quick clicks on a button are two clicks.
            button => pressed(button),
        },
        _ => None,
    }
}

/// What the left button does on a part that is not a palette colour.
fn pressed(part: Hit) -> Option<Msg> {
    match part {
        Hit::Primary => Some(Msg::EditColor(Side::Primary)),
        Hit::Secondary => Some(Msg::EditColor(Side::Secondary)),
        Hit::Swap => Some(Msg::SwapColors),
        Hit::Reset => Some(Msg::ResetColors),
        Hit::Add => Some(Msg::AddSwatch),
        Hit::Library => Some(Msg::Command(Command::Palettes)),
        Hit::Color(_) => None,
    }
}

/// What the status bar explains with the pointer on `part`.
fn hint(part: Hit) -> Option<Hint> {
    match part {
        Hit::Color(index) => Some(Hint::Swatch(index)),
        Hit::Add => Some(Hint::AddSwatch),
        Hit::Library => Some(Hint::Palettes),
        Hit::Primary | Hit::Secondary | Hit::Swap | Hit::Reset => None,
    }
}

#[cfg(test)]
mod tests;
