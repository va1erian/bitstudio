//! Drawing a roll.

use std::ops::Range;

use xui_core::backend::{Canvas, TextStyle};
use xui_core::geometry::Rect;
use xui_core::theme::Theme;
use xui_core::widget::Orientation;
use xui_core::widget::scrollbar::{ThumbState, paint_state};
use xui_core::{Color, Dip};

use super::grid::Grid;
use crate::model::{Lane, Mark, Roll, TOP};

const TEXT: Dip = Dip(11.0);

/// The colours of the tracks, for light and for dark backgrounds.
const LIGHT: [Color; 8] = [
    Color::hex(0x1f6fd0),
    Color::hex(0xc2570c),
    Color::hex(0x1b8a5a),
    Color::hex(0x9b3fb5),
    Color::hex(0xc22f4a),
    Color::hex(0x0f8597),
    Color::hex(0x8a6d00),
    Color::hex(0x5b5fc7),
];
const DARK: [Color; 8] = [
    Color::hex(0x6cb0ff),
    Color::hex(0xffa657),
    Color::hex(0x56d39b),
    Color::hex(0xd99bf0),
    Color::hex(0xff8095),
    Color::hex(0x5fd0e0),
    Color::hex(0xe3c44f),
    Color::hex(0xa3a8ff),
];

pub(super) fn color(theme: &Theme, track: usize) -> Color {
    let colors = if theme.is_dark { DARK } else { LIGHT };
    colors[track % colors.len()]
}

/// Whether a pitch has a black key.
fn black(pitch: u8) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// What is drawn over the notes.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    /// The track that is edited, and the frames of one of its steps.
    pub track: usize,
    pub step: u32,
    /// The frames where the next note goes.
    pub cursor: Range<u32>,
    pub selection: Option<Range<u32>>,
    /// The frame that plays.
    pub position: Option<u32>,
}

/// Draws `roll`, a stretch of a piece, of which some marks are `limited`: a
/// machine does not play them as they are written.
pub(super) fn paint(
    canvas: &mut dyn Canvas,
    theme: Theme,
    grid: &Grid,
    (roll, limited): (&Roll, &[usize]),
    marks: &Marks,
) {
    let body = grid.body();
    canvas.push_clip(body);
    canvas.fill_rect(body, theme.surface);
    rows(canvas, &theme, grid);
    steps(canvas, &theme, grid, (roll, marks));
    bars(canvas, &theme, grid, roll);
    if let Some(range) = &marks.selection {
        let shade = theme.surface.lerp(theme.accent, 0.25);
        canvas.fill_rect(span(grid, range), shade);
    }
    // The track that is edited is on top.
    let (front, back): (Vec<_>, Vec<_>) = roll.marks.iter().partition(|m| m.track == marks.track);
    for mark in back.into_iter().chain(front) {
        note(canvas, &theme, grid, mark, mark.track == marks.track);
    }
    for mark in limited.iter().filter_map(|at| roll.marks.get(*at)) {
        warn(canvas, &theme, grid, mark);
    }
    let cursor = span(grid, &marks.cursor);
    let thin = grid.px(Dip(1.5));
    let edge = Rect::new(cursor.left, body.top, cursor.left + thin, body.bottom);
    canvas.fill_rect(edge, theme.accent);
    // How long the next note is.
    let length = Rect::new(cursor.left, body.top, cursor.right, body.top + 2 * thin);
    canvas.fill_rect(length, theme.accent);
    if let Some(frame) = marks.position {
        let (x, width) = (grid.x(frame), grid.px(Dip(2.0)));
        canvas.fill_rect(Rect::new(x, body.top, x + width, body.bottom), theme.text);
    }
    canvas.pop_clip();
    ruler(canvas, &theme, grid, roll);
    names(canvas, &theme, grid, roll);
    for orientation in [Orientation::Horizontal, Orientation::Vertical] {
        let scroll = grid.scroll(orientation);
        if scroll.overflows() {
            let track = grid.bar(orientation);
            paint_state(
                canvas,
                track,
                scroll,
                orientation,
                theme,
                ThumbState::Normal,
            );
        }
    }
}

/// The part of the body that some frames take.
fn span(grid: &Grid, frames: &Range<u32>) -> Rect {
    let body = grid.body();
    let (left, right) = (grid.x(frames.start), grid.x(frames.end));
    Rect::new(left, body.top, right.max(left), body.bottom)
}

/// A line for each step of the track that is edited, if there is room.
fn steps(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, (roll, marks): (&Roll, &Marks)) {
    let body = grid.body();
    if marks.step == 0 || grid.width(marks.step) < grid.px(Dip(6.0)) {
        return;
    }
    let line = theme.surface.lerp(theme.text, 0.08);
    let first = grid.frame(body.left) / marks.step;
    for frame in (first..).map(|step| step * marks.step) {
        let x = grid.x(frame);
        if frame > roll.frames || x > body.right {
            break;
        }
        canvas.fill_rect(Rect::new(x, body.top, x + 1, body.bottom), line);
    }
}

fn rows(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid) {
    let body = grid.body();
    for row in 0..grid.rows() {
        let (top, bottom) = (grid.y(row), grid.y(row + 1));
        let lane = grid.lane(row);
        if matches!(lane, Lane::Pitch(pitch) if black(pitch)) {
            let shade = theme.surface.lerp(theme.text, 0.05);
            canvas.fill_rect(Rect::new(body.left, top, body.right, bottom), shade);
        }
        if matches!(lane, Lane::Pitch(pitch) if pitch > TOP) {
            let shade = theme.surface.lerp(theme.warning, 0.2);
            canvas.fill_rect(Rect::new(body.left, top, body.right, bottom), shade);
        }
        // Between octaves, and around each drum.
        if matches!(lane, Lane::Drum(_)) || matches!(lane, Lane::Pitch(p) if p % 12 == 11) {
            canvas.fill_rect(Rect::new(body.left, top, body.right, top + 1), theme.border);
        }
    }
}

fn bars(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, roll: &Roll) {
    let body = grid.body();
    let line = theme.surface.lerp(theme.text, 0.25);
    for frame in roll.bars.iter().chain([&roll.frames]) {
        let x = grid.x(*frame);
        canvas.fill_rect(Rect::new(x, body.top, x + 1, body.bottom), line);
    }
}

fn note(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, mark: &Mark, edited: bool) {
    let row = grid.row(mark.lane);
    // A gap of a pixel tells two notes from one that is twice as long.
    let right = (grid.x(mark.frames.end) - 1).max(grid.x(mark.frames.start) + 1);
    let place = Rect::new(
        grid.x(mark.frames.start),
        grid.y(row) + 1,
        right,
        grid.y(row + 1),
    );
    let body = grid.body();
    if place.right < body.left || place.left > body.right {
        return;
    }
    let strong = color(theme, mark.track);
    let faint = match (edited, mark.again) {
        (true, false) => 0.0,
        (false, false) => 0.45,
        (_, true) => 0.65,
    };
    let fill = strong.lerp(theme.surface, faint);
    canvas.fill_rounded_rect(place, 2.0, fill);
}

/// A line under a note.
fn warn(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, mark: &Mark) {
    let bottom = grid.y(grid.row(mark.lane) + 1);
    let (left, right) = (grid.x(mark.frames.start), grid.x(mark.frames.end) - 1);
    let place = Rect::new(left, bottom - grid.px(Dip(3.0)), right, bottom);
    canvas.fill_rect(place, theme.warning);
}

fn ruler(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, roll: &Roll) {
    let area = grid.ruler();
    let style = TextStyle::new(theme.text_secondary, TEXT).middle();
    let room = grid.px(Dip(28.0));
    let mut free = area.left;
    canvas.push_clip(area);
    for (number, &frame) in [0].iter().chain(&roll.bars).enumerate() {
        let x = grid.x(frame);
        if x >= free && x < area.right {
            let place = Rect::new(x + 2, area.top, x + room, area.bottom);
            canvas.draw_text(&(number + 1).to_string(), place, &style);
            free = x + room;
        }
    }
    canvas.pop_clip();
}

fn names(canvas: &mut dyn Canvas, theme: &Theme, grid: &Grid, roll: &Roll) {
    let area = grid.names();
    let style = TextStyle::new(theme.text_secondary, TEXT).middle();
    canvas.push_clip(area);
    for row in 0..grid.rows() {
        let name = match grid.lane(row) {
            // The C of each octave is enough to find the others.
            Lane::Pitch(pitch) if pitch % 12 == 0 => format!("C{}", i32::from(pitch) / 12 - 1),
            Lane::Pitch(_) => continue,
            Lane::Drum(drum) => roll.drums.get(drum).cloned().unwrap_or_default(),
        };
        // The text is higher than the lowest rows.
        let middle = (grid.y(row) + grid.y(row + 1)) / 2;
        let half = grid.px(Dip(8.0));
        let left = area.left + grid.px(Dip(8.0));
        let place = Rect::new(left, middle - half, area.right, middle + half);
        canvas.draw_text(&name, place, &style);
    }
    canvas.pop_clip();
}
