//! What the custom widgets of the Sound face have in common: a node that draws
//! itself, takes the keyboard and says what the user does.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{Build, Handle, build};
use xui_core::backend::{Canvas, Event, NodeKind, NodeSpec, Result, TextStyle, WidgetId};
use xui_core::geometry::{Point, Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::{Key, MouseButton};
use xui_core::theme::Theme;
use xui_core::widget::{Control, Placeable};
use xui_core::{Color, Dip};

use super::{Look, SoundMsg};

/// The size of the texts in these widgets.
pub(super) const TEXT: Dip = Dip(11.0);

/// The notches of the wheel that the page keys stand for.
const PAGE: i32 = 4;

/// The size of a widget in pixels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub width: i32,
    pub height: i32,
    pub dpi: u32,
}

impl Area {
    pub fn px(&self, length: f32) -> i32 {
        Dip(length).to_px(self.dpi).value()
    }
}

/// A canvas on which the widget's corner is at 0, 0, as it is for its events.
pub(crate) struct Frame<'a> {
    canvas: &'a mut dyn Canvas,
    corner: (i32, i32),
    pub area: Area,
    pub theme: Theme,
    /// Whether the widget has the keyboard.
    pub focused: bool,
}

impl Frame<'_> {
    pub fn px(&self, length: f32) -> i32 {
        self.area.px(length)
    }

    /// The whole widget.
    pub fn all(&self) -> Rect {
        Rect::new(0, 0, self.area.width, self.area.height)
    }

    fn at(&self, r: Rect) -> Rect {
        let (x, y) = self.corner;
        Rect::new(r.left + x, r.top + y, r.right + x, r.bottom + y)
    }

    fn point(&self, (x, y): (i32, i32)) -> Point {
        Point::new(x + self.corner.0, y + self.corner.1)
    }

    /// The canvas itself and where the widget's corner is on it.
    pub fn canvas(&mut self) -> (&mut dyn Canvas, (i32, i32)) {
        (&mut *self.canvas, self.corner)
    }

    pub fn fill(&mut self, rect: Rect, color: Color) {
        let rect = self.at(rect);
        self.canvas.fill_rect(rect, color);
    }

    pub fn round(&mut self, rect: Rect, color: Color) {
        let (rect, radius) = (self.at(rect), self.px(3.0) as f32);
        self.canvas.fill_rounded_rect(rect, radius, color);
    }

    pub fn outline(&mut self, rect: Rect, color: Color) {
        let (rect, radius) = (self.at(rect), self.px(3.0) as f32);
        let width = self.px(1.5) as f32;
        self.canvas.stroke_rounded_rect(rect, radius, color, width);
    }

    pub fn line(&mut self, from: (i32, i32), to: (i32, i32), color: Color) {
        let width = self.px(1.5) as f32;
        let (from, to) = (self.point(from), self.point(to));
        self.canvas.draw_line(from, to, color, width);
    }

    pub fn dot(&mut self, at: (i32, i32), radius: f32, color: Color) {
        let radius = self.px(radius) as f32;
        let at = self.point(at);
        self.canvas.fill_ellipse(at, radius, radius, color);
    }

    /// Writes `text`, cut off where `rect` ends.
    pub fn text(&mut self, text: &str, rect: Rect, style: &TextStyle) {
        let rect = self.at(rect);
        self.canvas.push_clip(rect);
        self.canvas.draw_text(text, rect, style);
        self.canvas.pop_clip();
    }

    /// Small text, in the middle of the height of its place.
    pub fn small(&self, color: Color) -> TextStyle {
        TextStyle::new(color, TEXT).middle()
    }
}

/// What a widget wants after an event.
#[derive(Default)]
pub(super) struct Reply {
    pub redraw: bool,
    pub say: Option<SoundMsg>,
}

impl Reply {
    pub fn none() -> Reply {
        Reply::default()
    }

    pub fn redraw() -> Reply {
        Reply {
            redraw: true,
            say: None,
        }
    }

    /// To someone who tries to change what cannot be changed.
    pub fn locked() -> Reply {
        Reply::say(SoundMsg::Locked)
    }

    pub fn say(message: SoundMsg) -> Reply {
        Reply {
            redraw: true,
            say: Some(message),
        }
    }
}

/// The state of a widget, how it looks and what it does.
pub(super) trait Face: 'static {
    /// Whether the Tab key stops here.
    const KEYS: bool = true;

    fn paint(&mut self, frame: &mut Frame<'_>);

    /// Pointer events count from the widget's corner. The pointer is captured
    /// while a button is down.
    fn handle(&mut self, event: &Event, area: Area) -> Reply;
}

/// Whether a drag that is under way has been taken away.
pub(super) fn cancels(event: &Event) -> bool {
    matches!(event, Event::CaptureChanged | Event::KillFocus)
}

pub(super) fn inside(rect: Rect, x: i32, y: i32) -> bool {
    (rect.left..rect.right).contains(&x) && (rect.top..rect.bottom).contains(&y)
}

/// Has `control` painted by `paint`, on a canvas that counts from its corner.
/// `focused` says whether it has the keyboard.
pub(crate) fn paint_with<M: 'static>(
    ui: &Ui<M>,
    control: &Control<M>,
    focused: Rc<std::cell::Cell<bool>>,
    paint: impl Fn(&mut Frame<'_>) + 'static,
) {
    let theme = ui.theme_handle();
    control.set_painter(Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let area = Area {
            width: bounds.width(),
            height: bounds.height(),
            dpi: canvas.dpi(),
        };
        canvas.push_clip(bounds);
        paint(&mut Frame {
            canvas,
            corner: (bounds.left, bounds.top),
            area,
            theme: theme.get(),
            focused: focused.get(),
        });
        canvas.pop_clip();
    }));
}

/// The node of a [`Face`].
pub(super) struct Surface<M: 'static, F: Face> {
    control: Control<M>,
    face: Rc<RefCell<F>>,
}

impl<M: 'static, F: Face> Surface<M, F> {
    pub fn new(
        ui: &Ui<M>,
        face: F,
        map: impl Fn(SoundMsg) -> M + 'static,
    ) -> Result<Surface<M, F>> {
        let spec = NodeSpec::new(NodeKind::Custom, Rect::default());
        let spec = if F::KEYS { spec.tab_stop() } else { spec };
        let control = Control::new(ui, &spec)?;
        let face = Rc::new(RefCell::new(face));
        let focused = Rc::new(std::cell::Cell::new(false));
        let painted = face.clone();
        paint_with(ui, &control, focused.clone(), move |frame| {
            painted.borrow_mut().paint(frame);
        });
        let (handled, ui, id) = (face.clone(), ui.clone(), control.id());
        control.on_events(move |event| {
            match event {
                Event::SetFocus | Event::KillFocus => {
                    focused.set(matches!(event, Event::SetFocus));
                    ui.invalidate(id);
                }
                // These may raise events themselves, so nothing is borrowed yet.
                Event::MouseDown {
                    button: MouseButton::Left,
                    ..
                } if F::KEYS => {
                    ui.focus(id);
                    ui.set_capture(id);
                }
                _ => {}
            }
            let bounds = ui.bounds(id);
            let area = Area {
                width: bounds.width(),
                height: bounds.height(),
                dpi: ui.dpi(),
            };
            let reply = handled.borrow_mut().handle(event, area);
            if reply.redraw {
                ui.invalidate(id);
            }
            if matches!(event, Event::MouseUp { .. }) {
                ui.release_capture();
            }
            let unused = reply.say.is_none() && !reply.redraw;
            match *event {
                // The wheel goes to what is under the pointer, and no further.
                Event::MouseWheel { delta, .. } if unused => Some(map(SoundMsg::Look(
                    Look::Scroll(-i32::from(delta.signum())),
                ))),
                Event::KeyDown {
                    key: key @ (Key::PAGE_UP | Key::PAGE_DOWN),
                    ..
                } if unused => {
                    let page = if key == Key::PAGE_UP { -PAGE } else { PAGE };
                    Some(map(SoundMsg::Look(Look::Scroll(page))))
                }
                _ => reply.say.map(&map),
            }
        });
        Ok(Surface { control, face })
    }

    /// Changes the state and shows it.
    pub fn with<T>(&self, change: impl FnOnce(&mut F) -> T) -> T {
        self.control.invalidate();
        change(&mut self.face.borrow_mut())
    }
}

/// The entry of a [`Surface`] in a layout.
pub(super) fn surface<M: 'static, F: Face + Default>(
    handle: &Handle<Surface<M, F>>,
    map: impl Fn(SoundMsg) -> M + 'static,
) -> Build<Surface<M, F>, M> {
    build(|ui| Surface::new(ui, F::default(), map)).bind(handle)
}

impl<M: 'static, F: Face> Placeable<M> for Surface<M, F> {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// It takes what its entry in the layout gives it.
    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}
