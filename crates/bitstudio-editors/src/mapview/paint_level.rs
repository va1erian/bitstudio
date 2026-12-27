//! Painting things and the camera over the tiles.

use rivet_assets::{Picture, Thing};
use xui_core::backend::{Canvas, TextStyle};
use xui_core::geometry::Rect;
use xui_core::{Dip, Theme};

use super::paint::{Origin, highlight};
use super::render::{Buffer, Look};
use super::state::{Guide, State};
use crate::catalog::Sprite;
use crate::map::{Area, Tool};

/// How visible a thing is that the camera would not find.
const FAR: u8 = 60;

/// How visible the next thing is under the pointer.
const GHOST: u8 = 150;

/// Draws the things, the outline of the screen and how far things live.
pub(super) fn level(buffer: &mut Buffer, state: &State, look: &Look) {
    let map = state.editor.document.map();
    let screen = state.level.screen(map, state.guide);
    let looks = state.editor.tool == Tool::Camera;
    if looks {
        shade_outside(buffer, state, &screen.grown(map.margin.into()), look);
    }
    for (index, one) in map.things.iter().enumerate() {
        let near = !looks || state.level.is_there(map, index, &screen);
        if let Some(place) = state.level.placing.place(map, index) {
            let area = state.level.covers(one, place);
            thing(
                buffer,
                state,
                one,
                &area,
                if near { 255 } else { FAR },
                look,
            );
        }
    }
    if looks {
        let lives = screen.grown(map.margin.into());
        frame(buffer, state, &lives, 1, look.accent);
    }
    if looks || state.guide != Guide::None {
        frame(buffer, state, &screen, 2, look.accent);
    }
}

/// Draws `one` where it covers `area`: its picture, or a box.
fn thing(buffer: &mut Buffer, state: &State, one: &Thing, area: &Area, opacity: u8, look: &Look) {
    let at = state.map.camera.spot_position(area.at);
    let zoom = state.map.camera.zoom();
    if let Some((picture, sprite)) = state.level.sprite(one) {
        buffer.picture(
            picture,
            corner(picture, &sprite),
            sprite.size,
            at,
            zoom,
            opacity,
        );
        return;
    }
    let known = state.level.kind_of(one).is_some();
    let color = if known { look.accent } else { look.missing };
    let size = (area.size.0 * zoom, area.size.1 * zoom);
    let faint = (u32::from(opacity) * 90 / 255) as u8;
    buffer.fill(at.0, at.1, size.0, size.1, color, faint);
    outline(
        buffer,
        (at.0, at.1, size.0, size.1),
        zoom.min(2),
        color,
        opacity,
    );
}

/// Where in the picture the frame of a sprite begins.
fn corner(picture: &Picture, sprite: &Sprite) -> (u32, u32) {
    let columns = (picture.width / sprite.size.0).max(1);
    let (column, row) = (sprite.frame % columns, sprite.frame / columns);
    (column * sprite.size.0, row * sprite.size.1)
}

fn outline(
    buffer: &mut Buffer,
    (x, y, w, h): (i32, i32, i32, i32),
    width: i32,
    color: [u8; 3],
    alpha: u8,
) {
    for (x, y, w, h) in [
        (x, y, w, width),
        (x, y + h - width, w, width),
        (x, y, width, h),
        (x + w - width, y, width, h),
    ] {
        buffer.fill(x, y, w, h, color, alpha);
    }
}

fn frame(buffer: &mut Buffer, state: &State, area: &Area, width: i32, color: [u8; 3]) {
    let (x, y) = state.map.camera.spot_position(area.at);
    let zoom = state.map.camera.zoom();
    let size = (area.size.0 * zoom, area.size.1 * zoom);
    outline(buffer, (x, y, size.0, size.1), width, color, 255);
}

/// Dims the part of the level where the camera finds nothing.
fn shade_outside(buffer: &mut Buffer, state: &State, area: &Area, look: &Look) {
    let zoom = state.map.camera.zoom();
    let (left, top) = state.map.camera.spot_position(area.at);
    let (right, bottom) = (left + area.size.0 * zoom, top + area.size.1 * zoom);
    let (width, height) = state.map.view();
    let (upper, lower) = (top.max(0), bottom.min(height));
    for (x, y, w, h) in [
        (0, 0, width, top),
        (0, bottom, width, height - bottom),
        (0, upper, left, lower - upper),
        (right, upper, width - right, lower - upper),
    ] {
        buffer.fill(x, y, w, h, look.desk, 120);
    }
}

/// The names, what is chosen and what a click would place, over the picture.
pub(super) fn overlay(canvas: &mut dyn Canvas, origin: Origin, state: &State, theme: &Theme) {
    if state.editor.tool != Tool::Things {
        return;
    }
    let map = state.editor.document.map();
    let selected = state.level.placing.selected(map);
    for (index, one) in map.things.iter().enumerate() {
        let Some(place) = state.level.placing.place(map, index) else {
            continue;
        };
        let pointed = selected == Some(index) || state.level.hover == Some(index);
        let bounds = on_screen(state, &state.level.covers(one, place));
        if pointed {
            highlight(canvas, origin.rect(bounds), theme);
        }
        if pointed || state.level.sprite(one).is_none() {
            name(canvas, origin.rect(bounds), &one.spec.kind, theme);
        }
    }
}

/// The thing a click at the pointer would place, as a picture for the canvas.
pub(super) fn ghost(state: &State, look: &Look) -> Option<(Buffer, (i32, i32))> {
    let placing = &state.level.placing;
    let free = state.level.hover.is_none() && !placing.is_dragging() && state.hover.is_some();
    if state.editor.tool != Tool::Things || !free {
        return None;
    }
    let next = placing.next.as_ref()?;
    let place = placing.landing(state.editor.document.map(), state.map.spot())?;
    let area = state.level.covers(next, place);
    let zoom = state.map.camera.zoom();
    let mut buffer = Buffer::new(area.size.0 * zoom, area.size.1 * zoom);
    match state.level.sprite(next) {
        Some((picture, sprite)) => {
            let from = corner(picture, &sprite);
            buffer.stamp(picture, from, sprite.size, zoom, GHOST);
        }
        None => buffer.wash(look.accent, 90),
    }
    Some((buffer, state.map.camera.spot_position(area.at)))
}

fn on_screen(state: &State, area: &Area) -> Rect {
    let (left, top) = state.map.camera.spot_position(area.at);
    let zoom = state.map.camera.zoom();
    let (width, height) = (area.size.0 * zoom, area.size.1 * zoom);
    Rect::new(left, top, left + width, top + height)
}

/// Writes `text` under `bounds`, on a ground of its own.
fn name(canvas: &mut dyn Canvas, bounds: Rect, text: &str, theme: &Theme) {
    let style = TextStyle::new(theme.text, Dip(11.0));
    let size = canvas.measure_text(text, &style);
    let (width, height) = (size.width + 8, size.height + 2);
    let left = (bounds.left + bounds.right - width) / 2;
    let rect = Rect::new(
        left,
        bounds.bottom + 2,
        left + width,
        bounds.bottom + 2 + height,
    );
    canvas.fill_rounded_rect(rect, 3.0, theme.input_background);
    let inner = Rect::new(rect.left + 4, rect.top + 1, rect.right, rect.bottom);
    canvas.draw_text(text, inner, &style);
}
