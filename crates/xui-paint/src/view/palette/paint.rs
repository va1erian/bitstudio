//! Drawing the Colors panel.

use xui_core::Theme;
use xui_core::backend::Canvas;
use xui_core::geometry::Rect;
use xui_core::icon::{Lucide, draw_icon};
use xui_core::theme::look;

use super::State;
use super::geometry::{Geometry, Hit};
use crate::model::Pixel;
use crate::view::color_of;

/// Draws the swatches, their buttons and the colour grid.
pub(super) fn paint(canvas: &mut dyn Canvas, state: &State, theme: &Theme) {
    // The placed rect is for hit-testing; a canvas may have its own origin.
    let geometry = Geometry {
        bounds: canvas.bounds(),
        ..state.geometry()
    };
    let hover = state.hover.get();
    let ring = |hit: Hit| {
        if hover == Some(hit) {
            theme.accent
        } else {
            theme.border
        }
    };
    look::band(canvas, theme);
    canvas.push_clip(geometry.bounds);

    for (hit, rect, color) in [
        (Hit::Secondary, geometry.secondary(), state.secondary.get()),
        (Hit::Primary, geometry.primary(), state.primary.get()),
    ] {
        fill_swatch(canvas, rect, color);
        canvas.stroke_rect(rect, ring(hit), 1.0);
    }

    let hot = |hit: Hit, rect: Rect, canvas: &mut dyn Canvas| {
        if hover == Some(hit) {
            canvas.fill_rounded_rect(rect, 3.0, theme.hover);
        }
    };
    let swap = geometry.swap();
    hot(Hit::Swap, swap, canvas);
    draw_icon(canvas, Lucide::Repeat, swap, theme.text, geometry.dpi);
    let reset = geometry.reset();
    hot(Hit::Reset, reset, canvas);
    draw_reset(canvas, reset, theme);

    let add = geometry.add();
    let room = state.swatches.borrow().has_room();
    if room {
        hot(Hit::Add, add, canvas);
    }
    let ink = if room {
        theme.text
    } else {
        theme.text_disabled
    };
    draw_icon(canvas, Lucide::Plus, add, ink, geometry.dpi);
    let library = geometry.library();
    hot(Hit::Library, library, canvas);
    draw_icon(
        canvas,
        Lucide::FolderOpen,
        library,
        theme.text,
        geometry.dpi,
    );

    for (index, color) in state.swatches.borrow().colors().iter().enumerate() {
        let Some(rect) = geometry.color(index) else {
            continue;
        };
        canvas.fill_rect(rect.shrink(1), color_of(*color));
        canvas.stroke_rect(rect.shrink(1), ring(Hit::Color(index)), 1.0);
    }
    canvas.pop_clip();
}

/// Fills `rect` with `color`; one that is not opaque is shown over a
/// checkerboard, mixed cell by cell, so its alpha can be seen.
pub(in crate::view) fn fill_swatch(canvas: &mut dyn Canvas, rect: Rect, color: Pixel) {
    if color[3] == 255 {
        canvas.fill_rect(rect, color_of(color));
        return;
    }
    let cell = (rect.width() / 4).max(2);
    let mut y = rect.top;
    while y < rect.bottom {
        let mut x = rect.left;
        while x < rect.right {
            let dark = ((x - rect.left) / cell + (y - rect.top) / cell) % 2 == 1;
            let grey = if dark { 204 } else { 255 };
            let under = [grey, grey, grey, 255];
            let part = Rect::new(
                x,
                y,
                (x + cell).min(rect.right),
                (y + cell).min(rect.bottom),
            );
            canvas.fill_rect(part, color_of(crate::model::source_over(under, color, 255)));
            x += cell;
        }
        y += cell;
    }
}

/// The reset glyph: a small black square in front of a white one, the colours
/// `D` restores.
fn draw_reset(canvas: &mut dyn Canvas, rect: Rect, theme: &Theme) {
    let side = (rect.width() * 5 / 11).max(3);
    let back = Rect::new(
        rect.right - side - rect.width() / 6,
        rect.bottom - side - rect.height() / 6,
        rect.right - rect.width() / 6,
        rect.bottom - rect.height() / 6,
    );
    let front = Rect::new(
        rect.left + rect.width() / 6,
        rect.top + rect.height() / 6,
        rect.left + rect.width() / 6 + side,
        rect.top + rect.height() / 6 + side,
    );
    canvas.fill_rect(back, color_of(crate::model::WHITE));
    canvas.stroke_rect(back, theme.border, 1.0);
    canvas.fill_rect(front, color_of([0, 0, 0, 255]));
}
