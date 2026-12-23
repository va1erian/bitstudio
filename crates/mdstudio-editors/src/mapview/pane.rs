//! A scrollable, zoomable grid on screen: what the map canvas and the tile
//! palette share. It turns pointer events into cell events, doing its own
//! scroll bars, panning and wheel.

use xui_core::geometry::Rect;
use xui_core::message::{Modifiers, MouseButton};
use xui_core::widget::Orientation;
use xui_core::widget::scrollbar::{Scroll, thumb};
use xui_core::{Dip, Px};

use crate::map::{Camera, Cell, PointerButton};

/// The thickness of a scroll bar.
const BAR: Dip = Dip(12.0);

/// A pointer event on a grid, in the widget's pixels.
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

/// What a pointer event means for the grid's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CellEvent {
    Press(Cell, PointerButton),
    Move(Cell),
    Release,
    Leave,
    /// Only the view changed, or nothing did.
    View,
}

#[derive(Clone, Copy, Debug)]
enum Grab {
    /// A scroll bar thumb: the axis, the pointer and origin when grabbed.
    Bar {
        horizontal: bool,
        pointer: i32,
        origin: i32,
    },
    /// Panning with the middle button: the last pointer position.
    Pan(i32, i32),
}

/// The scroll bar tracks of a pane, absent when the content fits.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bars {
    pub horizontal: Option<Rect>,
    pub vertical: Option<Rect>,
}

/// A grid of `cells` seen through a widget.
#[derive(Debug)]
pub(super) struct Pane {
    pub camera: Camera,
    pub cells: (u32, u32),
    /// The widget's size.
    size: (i32, i32),
    dpi: u32,
    grab: Option<Grab>,
}

impl Pane {
    pub(super) fn new(camera: Camera, cells: (u32, u32)) -> Pane {
        Pane {
            camera,
            cells,
            size: (0, 0),
            dpi: 96,
            grab: None,
        }
    }

    /// Records the widget's size and keeps the scroll within bounds.
    pub(super) fn resize(&mut self, size: (i32, i32), dpi: u32) {
        self.size = size;
        self.dpi = dpi;
        let view = self.view();
        self.camera.clamp(self.cells, view);
    }

    pub(super) fn size(&self) -> (i32, i32) {
        self.size
    }

    fn bar_width(&self) -> i32 {
        BAR.to_px(self.dpi).value()
    }

    /// Which bars are needed: one can make the other necessary.
    fn needed(&self) -> (bool, bool) {
        let content = self.camera.content(self.cells);
        let (width, height) = self.size;
        let bar = self.bar_width();
        let mut horizontal = content.0 > width;
        let vertical = content.1 > height - if horizontal { bar } else { 0 };
        horizontal = horizontal || content.0 > width - if vertical { bar } else { 0 };
        (horizontal, vertical)
    }

    /// The part of the widget that shows the grid.
    pub(super) fn view(&self) -> (i32, i32) {
        let (horizontal, vertical) = self.needed();
        let bar = self.bar_width();
        (
            (self.size.0 - if vertical { bar } else { 0 }).max(0),
            (self.size.1 - if horizontal { bar } else { 0 }).max(0),
        )
    }

    pub(super) fn bars(&self) -> Bars {
        let (horizontal, vertical) = self.needed();
        let (width, height) = self.view();
        Bars {
            horizontal: horizontal.then(|| Rect::new(0, height, width, self.size.1)),
            vertical: vertical.then(|| Rect::new(width, 0, self.size.0, height)),
        }
    }

    /// The thumb of the bar on `track`.
    pub(super) fn thumb(&self, track: Rect, horizontal: bool) -> Option<Rect> {
        let content = self.camera.content(self.cells);
        let view = self.view();
        let origin = self.camera.origin();
        let (scroll, orientation) = if horizontal {
            let scroll = Scroll {
                viewport: view.0,
                content: content.0,
                offset: origin.0,
            };
            (scroll, Orientation::Horizontal)
        } else {
            let scroll = Scroll {
                viewport: view.1,
                content: content.1,
                offset: origin.1,
            };
            (scroll, Orientation::Vertical)
        };
        thumb(track, scroll, orientation, self.dpi)
    }

    /// Zooms by `steps` around the middle of the view.
    pub(super) fn zoom_by(&mut self, steps: i32) {
        let view = self.view();
        let middle = (view.0 / 2, view.1 / 2);
        let zoom = self.camera.zoom() + steps;
        self.camera.zoom_to(zoom, middle, self.cells, view);
    }

    fn pan(&mut self, dx: i32, dy: i32) {
        let view = self.view();
        self.camera.pan(dx, dy, self.cells, view);
    }

    /// Handles `event`; the cell events are for the caller to act on.
    pub(super) fn handle(&mut self, event: Pointer) -> CellEvent {
        match event {
            Pointer::Down { x, y, button } => return self.down(x, y, button),
            Pointer::Move { x, y } => match self.grab {
                None => return CellEvent::Move(self.camera.cell_at(x, y)),
                Some(Grab::Pan(last_x, last_y)) => {
                    self.pan(last_x - x, last_y - y);
                    self.grab = Some(Grab::Pan(x, y));
                }
                Some(Grab::Bar {
                    horizontal,
                    pointer,
                    origin,
                }) => self.drag_bar(horizontal, if horizontal { x } else { y } - pointer, origin),
            },
            Pointer::Up | Pointer::Cancel => {
                if self.grab.take().is_none() {
                    return CellEvent::Release;
                }
            }
            Pointer::Wheel {
                x,
                y,
                notch,
                horizontal,
                modifiers,
            } => {
                if modifiers.ctrl {
                    let view = self.view();
                    let zoom = self.camera.zoom() + notch;
                    self.camera.zoom_to(zoom, (x, y), self.cells, view);
                } else {
                    let step = Px::new(2 * self.camera.cell_size()).value() * notch;
                    if horizontal {
                        self.pan(step, 0);
                    } else if modifiers.shift {
                        self.pan(-step, 0);
                    } else {
                        self.pan(0, -step);
                    }
                }
                return CellEvent::Move(self.camera.cell_at(x, y));
            }
            Pointer::Leave => return CellEvent::Leave,
        }
        CellEvent::View
    }

    fn down(&mut self, x: i32, y: i32, button: MouseButton) -> CellEvent {
        let view = self.view();
        if button == MouseButton::Middle {
            self.grab = Some(Grab::Pan(x, y));
            return CellEvent::View;
        }
        if x >= view.0 || y >= view.1 {
            self.grab_bar(x, y);
            return CellEvent::View;
        }
        let button = match button {
            MouseButton::Left => PointerButton::Primary,
            MouseButton::Right => PointerButton::Secondary,
            _ => return CellEvent::View,
        };
        CellEvent::Press(self.camera.cell_at(x, y), button)
    }

    /// Grabs the thumb, or pages towards a press beside it.
    fn grab_bar(&mut self, x: i32, y: i32) {
        let bars = self.bars();
        let view = self.view();
        let (horizontal, track) = match (bars.horizontal, bars.vertical) {
            (Some(track), _) if y >= view.1 && x < view.0 => (true, track),
            (_, Some(track)) if x >= view.0 && y < view.1 => (false, track),
            _ => return,
        };
        let Some(thumb) = self.thumb(track, horizontal) else {
            return;
        };
        let (at, start, end) = if horizontal {
            (x, thumb.left, thumb.right)
        } else {
            (y, thumb.top, thumb.bottom)
        };
        let origin = self.camera.origin();
        if (start..end).contains(&at) {
            self.grab = Some(Grab::Bar {
                horizontal,
                pointer: at,
                origin: if horizontal { origin.0 } else { origin.1 },
            });
        } else {
            let page = if at < start { -1 } else { 1 };
            if horizontal {
                self.pan(page * view.0, 0);
            } else {
                self.pan(0, page * view.1);
            }
        }
    }

    fn drag_bar(&mut self, horizontal: bool, moved: i32, origin: i32) {
        let content = self.camera.content(self.cells);
        let view = self.view();
        let (content, track) = if horizontal {
            (content.0, view.0)
        } else {
            (content.1, view.1)
        };
        let scaled = i64::from(moved) * i64::from(content) / i64::from(track.max(1));
        let target = i64::from(origin) + scaled;
        let now = self.camera.origin();
        let delta = |now: i32| i32::try_from(target - i64::from(now)).unwrap_or(0);
        if horizontal {
            self.pan(delta(now.0), 0);
        } else {
            self.pan(0, delta(now.1));
        }
    }
}
