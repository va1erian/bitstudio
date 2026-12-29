//! A canvas with the picture that the machines would draw, enlarged, and what an editor has to
//! say over it in full sharpness.

use rivet_raster::Picture;
use xui_core::Dip;
use xui_core::backend::{Canvas, ImageSampling, Rgba, Stroke, TextStyle};
use xui_core::color::Color;
use xui_core::geometry::{Point, Rect};
use xui_core::image::Image;

use crate::level::{Eye, View};

/// The largest picture that is drawn. A larger canvas shows it enlarged, with the pixels that
/// the machines have.
const MOST: [i32; 2] = [640, 480];

/// The size of such a canvas in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Screen(pub [i32; 2]);

impl Default for Screen {
    fn default() -> Screen {
        Screen(MOST)
    }
}

impl Screen {
    pub(crate) fn of(bounds: Rect) -> Screen {
        Screen([bounds.width(), bounds.height()].map(|side| side.max(1)))
    }

    /// How many pixels of the canvas are one of the picture.
    pub(crate) fn zoom(self) -> i32 {
        let times = |axis: usize| (self.0[axis] + MOST[axis] - 1) / MOST[axis];
        times(0).max(times(1)).max(1)
    }

    /// What a camera shows on it.
    pub(crate) fn view(self, eye: Eye) -> View {
        let zoom = self.zoom();
        let [width, height] = self.0.map(|side| (side + zoom - 1) / zoom);
        View::new(eye, width.max(1) as u32, height.max(1) as u32)
    }

    /// The pixel of the picture under one of the canvas.
    pub(crate) fn pixel(self, at: [i32; 2]) -> [f64; 2] {
        at.map(|part| (f64::from(part) + 0.5) / f64::from(self.zoom()))
    }
}

/// The picture for a canvas.
pub(crate) fn image(picture: &Picture, view: &View) -> Option<Image> {
    let [width, height] = view.pixels();
    let bytes = picture.pixels().iter().flat_map(|color| {
        let part = |shift: u16| {
            let five = (color >> shift & 31) as u8;
            five << 3 | five >> 2
        };
        [part(0), part(5), part(10), 255]
    });
    Image::from_rgba(width, height, bytes.collect::<Vec<u8>>()).ok()
}

/// Paints over a picture where something is in space.
pub(crate) struct Over<'a> {
    pub view: View,
    pub canvas: &'a mut dyn Canvas,
    zoom: f64,
    corner: [i32; 2],
}

impl<'a> Over<'a> {
    /// Shows `image`, which is what `view` sees, on all of a canvas.
    pub(crate) fn show(canvas: &'a mut dyn Canvas, image: &Image, view: View) -> Over<'a> {
        let bounds = canvas.bounds();
        let zoom = Screen::of(bounds).zoom();
        let (width, height) = (image.width() as i32 * zoom, image.height() as i32 * zoom);
        let (left, top) = (bounds.left, bounds.top);
        let target = Rect::new(left, top, left + width, top + height);
        canvas.draw_image_sampled(image, target, ImageSampling::Nearest);
        Over {
            view,
            canvas,
            zoom: f64::from(zoom),
            corner: [left, top],
        }
    }

    /// Where a pixel of the picture is on the canvas.
    pub(crate) fn point(&self, at: [f64; 2]) -> Point {
        let [x, y] = [0, 1].map(|axis| {
            let part = (at[axis] * self.zoom).clamp(-8000.0, 8000.0);
            part.round() as i32 + self.corner[axis]
        });
        Point::new(x, y)
    }

    /// Where a place is on the canvas, unless it is behind the camera.
    pub(crate) fn spot(&self, spot: [f64; 3]) -> Option<Point> {
        self.view.pixel(spot).map(|at| self.point(at))
    }

    pub(crate) fn line(&mut self, ends: [[f64; 3]; 2], color: Rgba, width: f32) {
        if let Some([from, to]) = self.view.line(ends) {
            let (from, to) = (self.point(from), self.point(to));
            let stroke = Stroke::new(width);
            self.canvas.draw_line_stroked(from, to, color, &stroke);
        }
    }

    /// Writes a name a little above a point of the canvas.
    pub(crate) fn name(&mut self, name: &str, above: Point) {
        let style = TextStyle::new(Color::rgb(255, 255, 255), Dip(12.0));
        let size = self.canvas.measure_text(name, &style);
        let (left, bottom) = (above.x - size.width / 2, above.y - 4);
        let text = Rect::new(left, bottom - size.height, left + size.width + 1, bottom);
        let around = Rect::new(text.left - 4, text.top - 1, text.right + 4, text.bottom + 1);
        let shade = Rgba::with_alpha(0, 0, 0, 130);
        self.canvas.fill_rect_rgba(around, shade);
        self.canvas.draw_text(name, text, &style);
    }
}
