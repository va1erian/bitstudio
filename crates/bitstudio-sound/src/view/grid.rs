//! Where a roll is on screen: rows of pitches and drums, columns of frames, and
//! how far both are scrolled.

use xui_core::Dip;
use xui_core::geometry::Rect;
use xui_core::widget::Orientation;
use xui_core::widget::scrollbar::{Scroll, THICKNESS};

use crate::model::{KEYS, LOWEST_KEY, Lane, Roll};

/// The width of the names of the rows.
const NAMES: Dip = Dip(52.0);
/// The height of the numbers of the bars.
const RULER: Dip = Dip(18.0);
/// The height of a row of a pitch.
const PITCH: Dip = Dip(10.0);
/// The height of a row of drums, which has a name to show.
const DRUM: Dip = Dip(15.0);
/// The width of a frame, and how far it can be zoomed.
const FRAME: f32 = 2.0;
const ZOOM: (f32, f32) = (0.125, 8.0);
/// The room after the last step, where a track can be made longer.
const MORE: Dip = Dip(48.0);
/// The highest pitch.
const TOP: u8 = LOWEST_KEY + KEYS - 1;
const PITCHES: i32 = KEYS as i32;

/// The place of a roll in a widget, in pixels from its corner.
#[derive(Clone, Debug)]
pub(super) struct Grid {
    /// The widget's corner: 0, except for drawing.
    corner: (i32, i32),
    size: (i32, i32),
    dpi: u32,
    zoom: f32,
    /// How much is scrolled out of view on the left and at the top.
    origin: (i32, i32),
    frames: u32,
    drums: i32,
}

impl Default for Grid {
    fn default() -> Grid {
        Grid {
            corner: (0, 0),
            size: (0, 0),
            dpi: 96,
            zoom: 1.0,
            origin: (0, 0),
            frames: 0,
            drums: 0,
        }
    }
}

impl Grid {
    pub(super) fn resize(&mut self, size: (i32, i32), dpi: u32) {
        (self.size, self.dpi) = (size, dpi);
        self.scroll_to(self.origin.0, self.origin.1);
    }

    /// Takes the measures of `roll`.
    pub(super) fn fit(&mut self, roll: &Roll) {
        self.frames = roll.frames;
        self.drums = roll.drums.len() as i32;
        self.scroll_to(self.origin.0, self.origin.1);
    }

    /// The same in the pixels of a canvas, on which the widget is at `x`, `y`.
    /// Pointer events are in the widget's own.
    pub(super) fn drawn_at(&self, x: i32, y: i32) -> Grid {
        Grid {
            corner: (x, y),
            ..self.clone()
        }
    }

    /// A rectangle measured from the widget's corner.
    fn rect(&self, left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        let (x, y) = self.corner;
        Rect::new(x + left, y + top, x + right, y + bottom)
    }

    pub(super) fn px(&self, length: Dip) -> i32 {
        length.to_px(self.dpi).value()
    }

    pub(super) fn dpi(&self) -> u32 {
        self.dpi
    }

    /// The part with the numbers of the bars.
    pub(super) fn ruler(&self) -> Rect {
        let body = self.body();
        Rect::new(body.left, self.corner.1, body.right, body.top)
    }

    /// The part with the names of the rows.
    pub(super) fn names(&self) -> Rect {
        let body = self.body();
        Rect::new(self.corner.0, body.top, body.left, body.bottom)
    }

    /// The part with the notes.
    pub(super) fn body(&self) -> Rect {
        let (left, top) = (self.px(NAMES), self.px(RULER));
        let bar = self.px(THICKNESS);
        let right = (self.size.0 - bar).max(left);
        self.rect(left, top, right, (self.size.1 - bar).max(top))
    }

    /// The track of a scroll bar.
    pub(super) fn bar(&self, orientation: Orientation) -> Rect {
        let body = self.body();
        match orientation {
            Orientation::Horizontal => Rect::new(
                body.left,
                body.bottom,
                body.right,
                self.corner.1 + self.size.1,
            ),
            Orientation::Vertical => Rect::new(
                body.right,
                body.top,
                self.corner.0 + self.size.0,
                body.bottom,
            ),
        }
    }

    pub(super) fn scroll(&self, orientation: Orientation) -> Scroll {
        let body = self.body();
        let (viewport, content, offset) = match orientation {
            Orientation::Horizontal => (
                body.width(),
                self.width(self.frames) + self.px(MORE),
                self.origin.0,
            ),
            Orientation::Vertical => (body.height(), self.top(self.rows()), self.origin.1),
        };
        Scroll {
            viewport,
            content,
            offset,
        }
    }

    /// Scrolls as far as there is something to see.
    pub(super) fn scroll_to(&mut self, x: i32, y: i32) {
        let most = |orientation| self.scroll(orientation).max_offset();
        self.origin = (
            x.clamp(0, most(Orientation::Horizontal)),
            y.clamp(0, most(Orientation::Vertical)),
        );
    }

    pub(super) fn scroll_by(&mut self, x: i32, y: i32) {
        self.scroll_to(self.origin.0 + x, self.origin.1 + y);
    }

    /// Doubles or halves the width of a frame, keeping what is at `x` there.
    pub(super) fn zoom(&mut self, closer: bool, x: i32) {
        let old = self.zoom;
        let factor = if closer { 2.0 } else { 0.5 };
        self.zoom = (old * factor).clamp(ZOOM.0, ZOOM.1);
        let inside = x - self.body().left;
        let at = (self.origin.0 + inside) as f32 * (self.zoom / old);
        self.scroll_to(at as i32 - inside, self.origin.1);
    }

    /// Turns the page when `frame` has just moved out of view on the right or
    /// back to the beginning. Who has scrolled away from `before` is left alone.
    pub(super) fn follow(&mut self, before: Option<u32>, frame: u32) {
        let body = self.body();
        let seen = |x: i32| (body.left..body.right).contains(&x);
        if before.is_none_or(|before| seen(self.x(before))) && !seen(self.x(frame)) {
            self.scroll_to(self.width(frame), self.origin.1);
        }
    }

    /// Scrolls sideways if `frame` is out of view, and so that some of what is
    /// around it can be seen.
    pub(super) fn reveal(&mut self, frame: u32) {
        let body = self.body();
        let (x, side) = (self.x(frame), self.px(MORE) / 2);
        let over = (x + side - body.right).max(0) - (body.left + side - x).max(0);
        self.scroll_by(over, 0);
    }

    /// Scrolls up or down to the middle of `rows` if none of them is in view.
    pub(super) fn show_rows(&mut self, rows: &[i32]) {
        let body = self.body();
        let seen = |row: &i32| self.y(*row) >= body.top && self.y(row + 1) <= body.bottom;
        let (Some(first), Some(last)) = (rows.iter().min(), rows.iter().max()) else {
            return;
        };
        if !rows.iter().any(seen) {
            let middle = (self.top(*first) + self.top(last + 1)) / 2;
            self.scroll_to(self.origin.0, middle - body.height() / 2);
        }
    }

    /// The width of a number of frames.
    pub(super) fn width(&self, frames: u32) -> i32 {
        let pixels = frames as f32 * self.scale();
        pixels.round() as i32
    }

    /// The pixels of a frame.
    fn scale(&self) -> f32 {
        FRAME * self.zoom * self.dpi as f32 / 96.0
    }

    pub(super) fn x(&self, frame: u32) -> i32 {
        self.body().left - self.origin.0 + self.width(frame)
    }

    /// The frame at `x`.
    pub(super) fn frame(&self, x: i32) -> u32 {
        let inside = x - self.body().left + self.origin.0;
        // Within a pixel of the next frame is on it, as `x` rounds.
        ((inside as f32 + 0.5) / self.scale()).max(0.0) as u32
    }

    pub(super) fn rows(&self) -> i32 {
        PITCHES + self.drums
    }

    /// How far a row is from the first one.
    fn top(&self, row: i32) -> i32 {
        let pitches = row.min(PITCHES);
        pitches * self.px(PITCH) + (row - pitches) * self.px(DRUM)
    }

    /// The row at `y`, or the nearest.
    pub(super) fn row_at(&self, y: i32) -> i32 {
        let below = (0..self.rows()).find(|row| y < self.y(row + 1));
        below.unwrap_or(self.rows() - 1)
    }

    /// The top of a row, counted from the highest pitch down to the last drum.
    pub(super) fn y(&self, row: i32) -> i32 {
        self.body().top - self.origin.1 + self.top(row)
    }

    pub(super) fn row(&self, lane: Lane) -> i32 {
        match lane {
            Lane::Pitch(pitch) => i32::from(TOP) - i32::from(pitch),
            Lane::Drum(drum) => PITCHES + drum as i32,
        }
    }

    /// What is in a row.
    pub(super) fn lane(&self, row: i32) -> Lane {
        match row - PITCHES {
            drum @ 0.. => Lane::Drum(drum as usize),
            _ => Lane::Pitch((i32::from(TOP) - row).clamp(0, 127) as u8),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(frames: u32) -> Grid {
        let mut grid = Grid::default();
        grid.fit(&Roll {
            frames,
            drums: vec!["kick".into()],
            ..Roll::default()
        });
        grid.resize((400, 300), 96);
        grid
    }

    #[test]
    fn drawing_is_shifted_as_a_whole() {
        let grid = grid(1000);
        let drawn = grid.drawn_at(30, 40);
        let bar = |grid: &Grid| grid.bar(Orientation::Horizontal);
        assert_eq!((drawn.x(5), drawn.y(2)), (grid.x(5) + 30, grid.y(2) + 40));
        assert_eq!((bar(&drawn).right, bar(&drawn).bottom), (388 + 30, 340));
        assert_eq!((drawn.names().left, drawn.ruler().top), (30, 40));
    }

    #[test]
    fn rows_go_from_high_to_low_and_then_drums() {
        let grid = grid(10);
        assert_eq!(grid.rows(), 97);
        assert_eq!(grid.row(Lane::Pitch(119)), 0);
        for row in 0..grid.rows() {
            assert_eq!(grid.row(grid.lane(row)), row);
        }
        assert_eq!(grid.lane(96), Lane::Drum(0));
    }

    #[test]
    fn scrolling_stays_within_the_roll() {
        let mut grid = grid(1000);
        grid.scroll_by(-50, -900);
        assert_eq!((grid.x(0), grid.y(0)), (grid.body().left, grid.body().top));
        grid.scroll_by(1_000_000, 0);
        assert_eq!(grid.x(1000), grid.body().right - 48);
        grid.resize((3000, 300), 96);
        assert_eq!(grid.x(0), grid.body().left);
    }

    #[test]
    fn what_is_drawn_somewhere_is_found_there() {
        let mut grid = grid(1000);
        grid.scroll_by(300, 0);
        for zoomed in 0..4 {
            for frame in 150..170 {
                assert_eq!(grid.frame(grid.x(frame)), frame, "{zoomed}");
            }
            grid.zoom(true, 100);
        }
        grid.show_rows(&[90, 96]);
        for row in [88, 96] {
            assert_eq!(grid.row_at(grid.y(row)), row);
        }
        grid.reveal(0);
        assert_eq!(grid.x(0), grid.body().left);
        grid.reveal(1000);
        assert!(grid.x(1000) < grid.body().right);
    }

    #[test]
    fn zooming_keeps_what_is_under_the_pointer() {
        let mut grid = grid(1000);
        grid.scroll_by(200, 0);
        let x = grid.x(150);
        grid.zoom(true, x);
        assert_eq!(grid.x(150), x);
        for _ in 0..20 {
            grid.zoom(false, x);
        }
        assert!(grid.width(1000) >= 200);
    }

    #[test]
    fn the_page_turns_only_for_who_is_following() {
        let mut grid = grid(1000);
        grid.follow(Some(10), 20);
        assert_eq!(grid.x(0), grid.body().left);
        grid.follow(Some(160), 170);
        assert_eq!(grid.x(170), grid.body().left);
        grid.follow(Some(10), 11);
        assert_eq!(grid.x(170), grid.body().left);
    }
}
