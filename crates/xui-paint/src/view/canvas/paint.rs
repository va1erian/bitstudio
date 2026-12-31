//! The canvas painter: the screen image 1:1, the brush ring, the Zoom
//! tool's rubber band and the marching ants.
//!
//! Shapes and gradients are real pixels in the layer while they are
//! being made (the model repaints them per frame), so nothing here previews
//! them; what is drawn here is never part of the picture.

use xui_core::Theme;
use xui_core::backend::Canvas;
use xui_core::geometry::{Point, Rect};

use super::ants;
use super::state::CanvasState;
use crate::model::tools::BrushOptions;
use crate::model::{Rect as PixelRect, Tool};

pub(super) fn paint(canvas: &mut dyn Canvas, state: &mut CanvasState, theme: &Theme) {
    let bounds = canvas.bounds();
    state.set_dpi(canvas.dpi());
    state.set_view(bounds);
    canvas.clear(theme.background);
    canvas.push_clip(bounds);

    // The screen image is already scaled to the zoom and covers only what is
    // visible, so it is drawn 1:1.
    if let Some((image, (x, y))) = state.screen() {
        let (width, height) = (image.width() as i32, image.height() as i32);
        let (left, top) = (bounds.left + x, bounds.top + y);
        canvas.draw_image(image, Rect::new(left, top, left + width, top + height));
    }
    let zoom = state.viewport().zoom();
    if let Some(cursor) = state.cursor
        && matches!(state.tool, Tool::Pencil | Tool::Brush | Tool::Eraser)
    {
        // xui gap: G4 — `Cursor` has no crosshair, so the canvas paints its own
        // brush ring.
        let brush = match state.tool {
            Tool::Pencil => BrushOptions {
                width: 1,
                ..state.brush
            },
            _ => state.brush,
        };
        let radius = (brush.width.max(1) as f32 * zoom as f32 / 2.0).max(1.0);
        // How far into the pixel under the pointer the brush has its centre.
        let inside = brush.center(0, 0);
        let screen = |pixels: f32| (f64::from(pixels) * zoom).round() as i32;
        let (x, y) = state.viewport().to_view(cursor.0, cursor.1);
        let center = Point::new(
            bounds.left + x + screen(inside.0),
            bounds.top + y + screen(inside.1),
        );
        canvas.stroke_ellipse(center, radius, radius, theme.text, 1.0);
    }
    if let Some((a, b)) = state.marquee {
        let rect = corner_box(state, bounds, PixelRect::from_points(a, b));
        canvas.stroke_rect(rect, theme.text, 1.0);
    }
    ants::draw(canvas, state, bounds);
    ants::draw_lasso(canvas, state, bounds);
    canvas.stroke_rect(bounds, theme.border, 1.0);
    canvas.pop_clip();
}

/// A picture rectangle in view coordinates, placed in the node.
fn corner_box(state: &CanvasState, bounds: Rect, rect: PixelRect) -> Rect {
    let vp = state.viewport();
    let (x0, y0) = vp.to_view(rect.x0, rect.y0);
    let (x1, y1) = vp.to_view(rect.x1, rect.y1);
    Rect::new(
        bounds.left + x0,
        bounds.top + y0,
        bounds.left + x1.max(x0 + 1),
        bounds.top + y1.max(y0 + 1),
    )
}
