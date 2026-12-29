//! Painting the figure: the picture that the machines would draw, with its joints over it.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::Dip;
use xui_core::backend::{Canvas, Painter, Rgba, TextStyle};
use xui_core::color::Color;
use xui_core::geometry::Rect;
use xui_core::image::Image;

use super::state::State;
use crate::figure::{Joint, Orbit};
use crate::widgets::{Over, Screen, image};

const WHITE: Color = Color::rgb(255, 255, 255);

/// How far a message is from the edges of the canvas.
const EDGE: i32 = 24;

/// What the picture in the cache was made from.
type Key = (u64, Option<(usize, usize)>, Orbit, Screen);

pub(super) fn painter(state: Rc<RefCell<State>>) -> Painter {
    let cache: RefCell<Option<(Key, Image)>> = RefCell::new(None);
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let mut state = state.borrow_mut();
        state.screen = Screen::of(bounds);
        let state = &*state;
        let view = state.view();
        let key = (state.read, state.pose(), state.orbit, state.screen);
        let mut cache = cache.borrow_mut();
        if cache.as_ref().is_none_or(|(known, _)| *known != key) {
            *cache = image(&state.picture(&view), &view).map(|image| (key, image));
        }
        if let Some((_, image)) = &*cache {
            canvas.push_clip(bounds);
            joints(&mut Over::show(canvas, image, view), state);
            problem(canvas, bounds, state);
            canvas.pop_clip();
        }
    })
}

/// The parts of the figure by their names, and which is on which. One that is only bones has
/// nothing else to show.
fn joints(over: &mut Over<'_>, state: &State) {
    let (Some(model), Some((movement, pose))) = (&state.model, state.pose()) else {
        return;
    };
    if !state.names && !model.is_bare() {
        return;
    }
    let joints: Vec<Joint<'_>> = model.joints(movement, pose);
    for joint in &joints {
        if let Some(on) = joint.on {
            over.line([on, joint.at], Rgba::with_alpha(255, 255, 255, 170), 2.0);
        }
    }
    for joint in &joints {
        if let Some(at) = over.spot(joint.at) {
            over.canvas.fill_ellipse(at, 3.5, 3.5, WHITE);
            over.name(joint.name, at);
        }
    }
}

/// Why there is no figure. While there is an older one, the status bar says it.
fn problem(canvas: &mut dyn Canvas, bounds: Rect, state: &State) {
    if let (None, Some(problem)) = (&state.model, &state.problem) {
        let text = Rect::new(
            bounds.left + EDGE,
            bounds.top + EDGE,
            bounds.right - EDGE,
            bounds.bottom - EDGE,
        );
        canvas.draw_text(problem, text, &TextStyle::new(WHITE, Dip(14.0)).wrapped());
    }
}
