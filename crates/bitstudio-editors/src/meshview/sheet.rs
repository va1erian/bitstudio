//! The texture of the faces that are chosen, with their corners on it.

use std::cell::{Cell as Shared, RefCell};
use std::rc::Rc;

use rivet_mir::space::Texture;
use xui_core::Theme;
use xui_core::backend::{ImageSampling, Painter, Stroke};
use xui_core::color::Color;
use xui_core::geometry::{Point, Rect};
use xui_core::image::Image;
use xui_core::message::MouseButton;

use super::paint::{fill, ink};
use super::state::State;
use crate::widgets::Pointer;

/// How far from a corner one can take hold of it, in pixels of the canvas.
const REACH: f64 = 9.0;

/// How much is left around the picture, so that corners at its edges can be seen.
const EDGE: i32 = 8;

/// A picture on a canvas: as large as it fits.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sheet {
    corner: [f64; 2],
    zoom: f64,
}

impl Sheet {
    fn of(bounds: Rect, [width, height]: [u32; 2]) -> Sheet {
        let room = [bounds.width(), bounds.height()].map(|side| f64::from(side - 2 * EDGE));
        let size = [width, height].map(|side| f64::from(side.max(1)));
        let zoom = (room[0] / size[0]).min(room[1] / size[1]).max(0.1);
        // Whole pixels look the same everywhere on the picture.
        let zoom = if zoom >= 1.0 { zoom.floor() } else { zoom };
        let corner = [0, 1].map(|axis| f64::from(EDGE) + (room[axis] - size[axis] * zoom) / 2.0);
        Sheet { corner, zoom }
    }

    /// The place on the picture under a pixel of the canvas.
    fn place(self, at: [i32; 2]) -> [f64; 2] {
        [0, 1].map(|axis| (f64::from(at[axis]) - self.corner[axis]) / self.zoom)
    }

    /// Where a place of the picture is on the canvas.
    pub(super) fn pixel(self, place: [f64; 2]) -> [i32; 2] {
        [0, 1].map(|axis| (self.corner[axis] + place[axis] * self.zoom).round() as i32)
    }
}

/// The colours of a texture, those that are not drawn see-through.
pub(super) fn picture_of(texture: &Texture) -> Option<Image> {
    let pixels = texture.pixels.iter().flat_map(|entry| {
        let color = texture.palette.get(usize::from(*entry)).copied();
        let color = color.unwrap_or_default();
        let part = |shift: u16| {
            let five = (color >> shift & 31) as u8;
            five << 3 | five >> 2
        };
        let seen = if color == 0 { 0 } else { 255 };
        [part(0), part(5), part(10), seen]
    });
    let (width, height) = (texture.width.into(), texture.height.into());
    Image::from_rgba(width, height, pixels.collect::<Vec<u8>>()).ok()
}

pub(super) fn painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let mut state = state.borrow_mut();
        let Some((_, image)) = &state.sheet else {
            return;
        };
        let image = image.clone();
        let sheet = Sheet::of(bounds, [image.width(), image.height()]);
        state.laid = sheet;
        let point = |place: [f64; 2]| {
            let [x, y] = sheet.pixel(place);
            Point::new(bounds.left + x, bounds.top + y)
        };
        let from = point([0.0; 2]);
        let to = point([image.width().into(), image.height().into()]);
        canvas.push_clip(bounds);
        let target = Rect::new(from.x, from.y, to.x, to.y);
        canvas.draw_image_sampled(&image, target, ImageSampling::Nearest);
        let Color { r, g, b, .. } = theme.get().accent;
        let accent = [r, g, b];
        for (_, places) in state.editor.on_sheet() {
            let corners = places.iter().map(|place| point(place.map(f64::from)));
            let corners: Vec<Point> = corners.collect();
            fill(canvas, &corners, ink(accent, 0.2));
            for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                canvas.draw_line_stroked(*from, *to, ink(accent, 1.0), &Stroke::new(1.5));
            }
            for corner in &corners {
                canvas.fill_ellipse(*corner, 3.5, 3.5, Color::rgb(r, g, b));
            }
        }
        canvas.pop_clip();
    })
}

impl State {
    /// Something of the pointer on the texture.
    pub(super) fn sheet_pointer(&mut self, pointer: Pointer) {
        match pointer {
            Pointer::Down {
                x,
                y,
                button: MouseButton::Left,
                ..
            } => {
                let reach = REACH / self.laid.zoom.max(0.1);
                self.editor.hold_on_sheet(self.laid.place([x, y]), reach);
            }
            Pointer::Move { x, y } if self.editor.is_holding() => {
                self.editor.drag_on_sheet(self.laid.place([x, y]));
                self.touch();
            }
            Pointer::Up | Pointer::Cancel if self.editor.is_holding() => {
                self.editor.let_go();
                self.touch();
            }
            _ => {}
        }
    }
}
