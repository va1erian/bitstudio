//! Painting the level: the picture that the machines would draw, enlarged, with what the
//! editor has to say drawn over it in full sharpness.

use std::cell::{Cell as Shared, RefCell};
use std::rc::Rc;

use rivet_space::level::What;
use xui_core::Theme;
use xui_core::backend::{Painter, Rgba, Stroke};
use xui_core::color::Color;
use xui_core::geometry::Point;
use xui_core::image::Image;

use super::state::State;
use crate::level::{Body, Tool, hits};
use crate::widgets::{Over, Screen, image};

/// How many squares the grid reaches to each side.
const SQUARES: i32 = 8;

/// What the picture in the cache was made from.
type Key = (u64, Screen);

pub(super) fn painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    let cache: RefCell<Option<(Key, Image)>> = RefCell::new(None);
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let mut state = state.borrow_mut();
        state.screen = Screen::of(bounds);
        let state = &*state;
        let view = state.view();
        let bodies = state.bodies();
        let ghost = state.ghost();
        let key = (state.revision, state.screen);
        let mut cache = cache.borrow_mut();
        if cache.as_ref().is_none_or(|(known, _)| *known != key) {
            let all: Vec<Body<'_>> = bodies.iter().chain(&ghost).copied().collect();
            let image = image(&state.shot().draw(&view, &all, state.fog), &view);
            *cache = image.map(|image| (key, image));
        }
        if let Some((_, image)) = &*cache {
            canvas.push_clip(bounds);
            let mut marks = Marks {
                state,
                over: Over::show(canvas, image, view),
                theme: theme.get(),
            };
            marks.draw(&bodies, ghost.as_ref());
            canvas.pop_clip();
        }
    })
}

/// What is drawn over the picture.
struct Marks<'a> {
    state: &'a State,
    over: Over<'a>,
    theme: Theme,
}

impl Marks<'_> {
    fn draw(&mut self, bodies: &[Body<'_>], ghost: Option<&Body<'_>>) {
        let state = self.state;
        if state.frame {
            self.frame();
        }
        let places = state.editor.tool == Tool::Place;
        let chosen = state.editor.selected().filter(|_| !places);
        let chosen = chosen.and_then(|index| bodies.get(index));
        if state.grid && state.editor.tool != Tool::Light {
            self.grid(ghost.or(chosen));
        }
        for body in bodies.iter().filter(|body| body.is_hidden) {
            self.outline(body, 1.0, 0.45);
        }
        if state.editor.tool == Tool::Choose
            && state.grip.is_none()
            && let Some(hover) = state.hover
        {
            let ray = self.over.view.ray(state.screen.pixel(hover));
            let hit = hits(&ray, bodies).first().map(|(index, _)| &bodies[*index]);
            if let Some(body) = hit {
                self.outline(body, 1.0, 0.8);
            }
        }
        for body in chosen.into_iter().chain(ghost) {
            self.outline(body, 2.0, 1.0);
        }
        self.names(bodies);
    }

    /// The part of the picture that a game would show.
    fn frame(&mut self) {
        let ([left, top], [width, height]) = self.over.view.frame();
        let from = self.over.point([left, top]);
        let to = self.over.point([left + width, top + height]);
        let color = Rgba::with_alpha(255, 255, 255, 110);
        // Edges of the canvas need no line.
        let sides = [
            (left > 0.5, [from, Point::new(from.x, to.y)]),
            (left > 0.5, [Point::new(to.x, from.y), to]),
            (top > 0.5, [from, Point::new(to.x, from.y)]),
            (top > 0.5, [Point::new(from.x, to.y), to]),
        ];
        for (_, [from, to]) in sides.into_iter().filter(|(is_seen, _)| *is_seen) {
            let canvas = &mut self.over.canvas;
            canvas.draw_line_stroked(from, to, color, &Stroke::new(1.0));
        }
    }

    /// Squares around what is chosen or placed, as high as it is, or else around the middle
    /// of the level.
    fn grid(&mut self, around: Option<&Body<'_>>) {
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
            self.over.line(along, color, 1.0);
            self.over.line(across, color, 1.0);
        }
    }

    /// The box around something.
    fn outline(&mut self, body: &Body<'_>, width: f32, strong: f32) {
        let Color { r, g, b, .. } = self.theme.accent;
        let color = Rgba::with_alpha(r, g, b, (255.0 * strong) as u8);
        for edge in body.edges() {
            self.over.line(edge, color, width);
        }
    }

    /// The names of the things that have no look.
    fn names(&mut self, bodies: &[Body<'_>]) {
        let level = self.state.level();
        for (line, body) in level.placed.iter().zip(bodies) {
            let What::Thing(spec) = &line.what.what else {
                continue;
            };
            let (middle, reach) = body.middle();
            let above = [middle[0], middle[1] + reach, middle[2]];
            if let Some(at) = self.over.spot(above).filter(|_| body.is_mark) {
                self.over.name(&spec.kind, at);
            }
        }
    }
}
