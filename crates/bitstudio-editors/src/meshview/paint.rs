//! Painting the mesh: the picture that the machines would draw, with its edges and points and
//! what is chosen over it.

use std::cell::{Cell as Shared, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use xui_core::Theme;
use xui_core::backend::{Canvas, Painter, PathPlacement, PathSeg, Rgba, Stroke};
use xui_core::color::Color;
use xui_core::geometry::{Point, Rect};
use xui_core::image::Image;

use super::state::State;
use crate::figure::Orbit;
use crate::mesh::{Chosen, Edge, Kind, One, Sight, edge_after};
use crate::widgets::{Over, Screen, image};

/// The colour of what is wrong.
const WRONG: [u8; 3] = [0xFF, 0x60, 0x50];
/// The colour of an edge at which the skin of a mesh ends. Not every mesh needs to be closed.
const OPEN: [u8; 3] = [0xFF, 0xB0, 0x30];
const WHITE: [u8; 3] = [0xFF; 3];

/// What the picture in the cache was made from.
type Key = (u64, Orbit, Screen, bool);

/// The picture, and what one sees of the mesh on it.
struct Shot {
    key: Key,
    image: Image,
    points: BTreeSet<usize>,
    edges: BTreeSet<Edge>,
}

pub(super) fn painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    let cache: RefCell<Option<Shot>> = RefCell::new(None);
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let mut state = state.borrow_mut();
        state.screen = Screen::of(bounds);
        let state = &*state;
        let view = state.view();
        let key = (state.revision, state.orbit, state.screen, state.through);
        let sight = state.sight();
        let mut cache = cache.borrow_mut();
        if cache.as_ref().is_none_or(|shot| shot.key != key) {
            *cache = image(&state.picture(&view), &view).map(|image| Shot {
                key,
                image,
                points: sight.points().into_iter().map(|(point, _)| point).collect(),
                edges: sight.edges().into_iter().collect(),
            });
        }
        if let Some(shot) = &*cache {
            canvas.push_clip(bounds);
            let Color { r, g, b, .. } = theme.get().accent;
            let mut marks = Marks {
                state,
                over: Over::show(canvas, &shot.image, view),
                sight: &sight,
                shot,
                accent: [r, g, b],
            };
            marks.draw();
            canvas.pop_clip();
        }
    })
}

/// A colour, of which as much is seen as `strong` says.
pub(super) fn ink([r, g, b]: [u8; 3], strong: f32) -> Rgba {
    Rgba::with_alpha(r, g, b, (255.0 * strong) as u8)
}

/// Fills what lies between points of the canvas.
pub(super) fn fill(canvas: &mut dyn Canvas, corners: &[Point], color: Rgba) {
    let mut corners = corners.iter().map(|at| (at.x as f32, at.y as f32));
    let Some((x, y)) = corners.next() else { return };
    let mut path = vec![PathSeg::MoveTo(x, y)];
    path.extend(corners.map(|(x, y)| PathSeg::LineTo(x, y)));
    path.push(PathSeg::Close);
    let at = PathPlacement {
        scale: 1.0,
        x: 0.0,
        y: 0.0,
    };
    canvas.fill_path(&path, at, color);
}

/// What is drawn over the picture.
struct Marks<'a> {
    state: &'a State,
    over: Over<'a>,
    sight: &'a Sight<'a>,
    shot: &'a Shot,
    accent: [u8; 3],
}

impl Marks<'_> {
    fn draw(&mut self) {
        for edge in &self.shot.edges {
            self.edge(*edge, ink(WHITE, 0.35), 1.0);
        }
        self.flaws();
        let hover = self.state.hover.filter(|_| self.state.grip.is_none());
        if let Some((one, _)) = hover.and_then(|at| self.state.under(at)) {
            self.one(one, ink(self.accent, 0.7), 0.15);
        }
        if self.state.editor.chosen().kind() == Kind::Points {
            for point in &self.shot.points {
                self.point(*point, WHITE, 2.5);
            }
        }
        self.chosen();
        self.frame();
    }

    fn edge(&mut self, edge: Edge, color: Rgba, width: f32) {
        self.over.line(self.sight.ends(edge), color, width);
    }

    fn point(&mut self, point: usize, [r, g, b]: [u8; 3], radius: f32) {
        let [spot, _] = self.sight.ends([point; 2]);
        if let Some(at) = self.over.spot(spot) {
            let edge = Color::rgb(0, 0, 0);
            let canvas = &mut self.over.canvas;
            canvas.fill_ellipse(at, radius + 1.0, radius + 1.0, edge);
            canvas.fill_ellipse(at, radius, radius, Color::rgb(r, g, b));
        }
    }

    /// A face with its edges.
    fn face(&mut self, face: usize, color: Rgba, filled: f32) {
        let corners = self.sight.face(face);
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            self.over.line([*from, *to], color, 2.0);
        }
        let there = corners.iter().map(|corner| self.over.spot(*corner));
        // One that reaches behind the camera has its edges only.
        if let Some(there) = there.collect::<Option<Vec<Point>>>() {
            let color = Rgba {
                a: (255.0 * filled) as u8,
                ..color
            };
            fill(self.over.canvas, &there, color);
        }
    }

    fn one(&mut self, one: One, color: Rgba, filled: f32) {
        match one {
            One::Point(point) => self.point(point, self.accent, 3.0),
            One::Edge(edge) => self.edge(edge, color, 3.0),
            One::Face(face) => self.face(face, color, filled),
        }
    }

    /// What is chosen, also where something hides it.
    fn chosen(&mut self) {
        let color = ink(self.accent, 1.0);
        match self.state.editor.chosen() {
            Chosen::Points(points) => {
                for point in points {
                    self.point(*point, self.accent, 4.0);
                }
            }
            Chosen::Edges(edges) => {
                for edge in edges {
                    self.edge(*edge, color, 3.0);
                }
            }
            Chosen::Faces(faces) => {
                for face in faces {
                    self.face(*face, color, 0.2);
                }
            }
        }
    }

    /// What is wrong with the faces, at the faces.
    fn flaws(&mut self) {
        let mesh = self.state.editor.mesh();
        let flaws = &self.state.flaws;
        for [face, corner] in &flaws.open {
            // A drag may have others by now.
            let edge = mesh.faces.get(*face).map(|face| edge_after(face, *corner));
            if let Some(edge) = edge {
                self.edge(edge, ink(OPEN, 0.9), 2.0);
            }
        }
        let refused = flaws.refused.iter().map(|(face, _)| *face);
        let wrong = flaws.crossing.iter().flatten().copied().chain(refused);
        // One that goes through several is still filled once.
        let wrong: BTreeSet<usize> = wrong.filter(|face| *face < mesh.faces.len()).collect();
        for face in wrong {
            self.face(face, ink(WRONG, 0.9), 0.15);
        }
    }

    /// The box that one draws around what to choose.
    fn frame(&mut self) {
        let Some([[ax, ay], [bx, by]]) = self.state.frame() else {
            return;
        };
        let corner = self.over.canvas.bounds();
        let (left, top) = (corner.left + ax.min(bx), corner.top + ay.min(by));
        let (right, bottom) = (corner.left + ax.max(bx), corner.top + ay.max(by));
        let canvas = &mut self.over.canvas;
        canvas.fill_rect_rgba(Rect::new(left, top, right, bottom), ink(self.accent, 0.15));
        let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
        let corners = corners.map(|(x, y)| Point::new(x, y));
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            canvas.draw_line_stroked(*from, *to, ink(self.accent, 1.0), &Stroke::new(1.0));
        }
    }
}
