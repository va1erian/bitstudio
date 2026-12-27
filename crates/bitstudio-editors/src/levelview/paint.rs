//! Painting the level: the picture that the machines would draw, enlarged, with what the
//! editor has to say drawn over it in full sharpness.

use std::cell::{Cell as Shared, RefCell};
use std::rc::Rc;

use rivet_raster::Picture;
use rivet_space::level::What;
use xui_core::Dip;
use xui_core::Theme;
use xui_core::backend::{Canvas, ImageSampling, Painter, Rgba, Stroke, TextStyle};
use xui_core::color::Color;
use xui_core::geometry::{Point, Rect};
use xui_core::image::Image;

use super::state::State;
use crate::level::{Body, Tool, View, hits};

/// How many squares the grid reaches to each side.
const SQUARES: i32 = 8;

/// What the picture in the cache was made from.
type Key = (u64, [i32; 2]);

pub(super) fn painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    let cache: RefCell<Option<(Key, Image)>> = RefCell::new(None);
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let mut state = state.borrow_mut();
        state.size = [bounds.width(), bounds.height()].map(|side| side.max(1));
        let state = &*state;
        let view = state.view();
        let bodies = state.bodies();
        let ghost = state.ghost();
        let key = (state.revision, state.size);
        let mut cache = cache.borrow_mut();
        if cache.as_ref().is_none_or(|(known, _)| *known != key) {
            let all: Vec<Body<'_>> = bodies.iter().chain(&ghost).copied().collect();
            let image = image(&state.shot().draw(&view, &all, state.fog), &view);
            *cache = image.map(|image| (key, image));
        }
        if let Some((_, image)) = &*cache {
            let zoom = state.zoom();
            let (width, height) = (image.width() as i32 * zoom, image.height() as i32 * zoom);
            let (left, top) = (bounds.left, bounds.top);
            let target = Rect::new(left, top, left + width, top + height);
            canvas.push_clip(bounds);
            canvas.draw_image_sampled(image, target, ImageSampling::Nearest);
            let over = Over {
                state,
                view,
                zoom: f64::from(zoom),
                corner: [left, top],
                theme: theme.get(),
            };
            over.draw(canvas, &bodies, ghost.as_ref());
            canvas.pop_clip();
        }
    })
}

/// The picture for the canvas.
fn image(picture: &Picture, view: &View) -> Option<Image> {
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

/// What is drawn over the picture.
struct Over<'a> {
    state: &'a State,
    view: View,
    zoom: f64,
    corner: [i32; 2],
    theme: Theme,
}

impl Over<'_> {
    fn draw(&self, canvas: &mut dyn Canvas, bodies: &[Body<'_>], ghost: Option<&Body<'_>>) {
        let state = self.state;
        if state.frame {
            self.frame(canvas);
        }
        let places = state.editor.tool == Tool::Place;
        let chosen = state.editor.selected().filter(|_| !places);
        let chosen = chosen.and_then(|index| bodies.get(index));
        if state.grid && state.editor.tool != Tool::Light {
            self.grid(canvas, ghost.or(chosen));
        }
        for body in bodies.iter().filter(|body| body.is_hidden) {
            self.outline(canvas, body, 1.0, 0.45);
        }
        if state.editor.tool == Tool::Choose
            && state.grip.is_none()
            && let Some(hover) = state.hover
        {
            let ray = self.view.ray(state.pixel(hover));
            let hit = hits(&ray, bodies).first().map(|(index, _)| &bodies[*index]);
            if let Some(body) = hit {
                self.outline(canvas, body, 1.0, 0.8);
            }
        }
        for body in chosen.into_iter().chain(ghost) {
            self.outline(canvas, body, 2.0, 1.0);
        }
        self.names(canvas, bodies);
    }

    /// Where a pixel of the picture is on the canvas.
    fn point(&self, at: [f64; 2]) -> Point {
        let [x, y] = [0, 1].map(|axis| {
            let part = (at[axis] * self.zoom).clamp(-8000.0, 8000.0);
            part.round() as i32 + self.corner[axis]
        });
        Point::new(x, y)
    }

    fn line(&self, canvas: &mut dyn Canvas, ends: [[f64; 3]; 2], color: Rgba, width: f32) {
        if let Some([from, to]) = self.view.line(ends) {
            let (from, to) = (self.point(from), self.point(to));
            canvas.draw_line_stroked(from, to, color, &Stroke::new(width));
        }
    }

    /// The part of the picture that a game would show.
    fn frame(&self, canvas: &mut dyn Canvas) {
        let ([left, top], [width, height]) = self.view.frame();
        let from = self.point([left, top]);
        let to = self.point([left + width, top + height]);
        let color = Rgba::with_alpha(255, 255, 255, 110);
        // Edges of the canvas need no line.
        let sides = [
            (left > 0.5, [from, Point::new(from.x, to.y)]),
            (left > 0.5, [Point::new(to.x, from.y), to]),
            (top > 0.5, [from, Point::new(to.x, from.y)]),
            (top > 0.5, [Point::new(from.x, to.y), to]),
        ];
        for (_, [from, to]) in sides.into_iter().filter(|(is_seen, _)| *is_seen) {
            canvas.draw_line_stroked(from, to, color, &Stroke::new(1.0));
        }
    }

    /// Squares around what is chosen or placed, as high as it is, or else around the middle
    /// of the level.
    fn grid(&self, canvas: &mut dyn Canvas, around: Option<&Body<'_>>) {
        let step = f64::from(self.state.editor.snap.max(500)) / 1000.0;
        let [x, high, z] = around.map_or([0.0; 3], |body| body.at);
        let [x, z] = [x, z].map(|part| (part / step).round() * step);
        let reach = step * f64::from(SQUARES);
        for number in -SQUARES..=SQUARES {
            let off = step * f64::from(number);
            let color = match number {
                0 => Rgba::with_alpha(255, 255, 255, 120),
                _ => Rgba::with_alpha(255, 255, 255, 45),
            };
            let along = [[x + off, high, z - reach], [x + off, high, z + reach]];
            let across = [[x - reach, high, z + off], [x + reach, high, z + off]];
            self.line(canvas, along, color, 1.0);
            self.line(canvas, across, color, 1.0);
        }
    }

    /// The box around something.
    fn outline(&self, canvas: &mut dyn Canvas, body: &Body<'_>, width: f32, strong: f32) {
        let Color { r, g, b, .. } = self.theme.accent;
        let color = Rgba::with_alpha(r, g, b, (255.0 * strong) as u8);
        for edge in body.edges() {
            self.line(canvas, edge, color, width);
        }
    }

    /// The names of the things that have no look.
    fn names(&self, canvas: &mut dyn Canvas, bodies: &[Body<'_>]) {
        let style = TextStyle::new(Color::rgb(255, 255, 255), Dip(12.0));
        let level = self.state.level();
        for (line, body) in level.placed.iter().zip(bodies) {
            let What::Thing(spec) = &line.what.what else {
                continue;
            };
            let (middle, reach) = body.middle();
            let above = [middle[0], middle[1] + reach, middle[2]];
            let Some(at) = self.view.pixel(above).filter(|_| body.is_mark) else {
                continue;
            };
            let Point { x, y } = self.point(at);
            let size = canvas.measure_text(&spec.kind, &style);
            let (left, bottom) = (x - size.width / 2, y - 4);
            let text = Rect::new(left, bottom - size.height, left + size.width + 1, bottom);
            let around = Rect::new(text.left - 4, text.top - 1, text.right + 4, text.bottom + 1);
            canvas.fill_rect_rgba(around, Rgba::with_alpha(0, 0, 0, 130));
            canvas.draw_text(&spec.kind, text, &style);
        }
    }
}
