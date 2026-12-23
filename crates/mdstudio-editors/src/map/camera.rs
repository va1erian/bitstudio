//! Zoom and scroll of a grid of tiles seen through a window.

use super::Cell;
use super::tileset::TILE;

/// The largest number of device pixels per tile pixel.
pub const MAX_ZOOM: i32 = 16;

/// How a grid of cells is shown: an integer zoom, and the content pixel at the
/// view's top left corner (negative when the content is centred).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Camera {
    zoom: i32,
    origin: (i32, i32),
    /// Whether content smaller than the view sits in its middle.
    centred: bool,
}

impl Camera {
    /// A camera at `zoom`; `centred` puts small content in the middle.
    pub fn new(zoom: i32, centred: bool) -> Camera {
        Camera {
            zoom: zoom.clamp(1, MAX_ZOOM),
            origin: (0, 0),
            centred,
        }
    }

    /// Device pixels per tile pixel.
    pub fn zoom(&self) -> i32 {
        self.zoom
    }

    /// The content pixel at the view's top left.
    pub fn origin(&self) -> (i32, i32) {
        self.origin
    }

    /// The side of a cell on screen.
    pub fn cell_size(&self) -> i32 {
        TILE as i32 * self.zoom
    }

    /// The size of a `cells` grid on screen.
    pub fn content(&self, cells: (u32, u32)) -> (i32, i32) {
        let side = |n: u32| i32::try_from(n).unwrap_or(0) * self.cell_size();
        (side(cells.0), side(cells.1))
    }

    /// Brings the origin back within bounds, or centres content that fits.
    pub fn clamp(&mut self, cells: (u32, u32), view: (i32, i32)) {
        let content = self.content(cells);
        let axis = |origin: i32, content: i32, view: i32| {
            if content > view {
                origin.clamp(0, content - view)
            } else if self.centred {
                -((view - content) / 2)
            } else {
                0
            }
        };
        self.origin = (
            axis(self.origin.0, content.0, view.0),
            axis(self.origin.1, content.1, view.1),
        );
    }

    /// Scrolls by `dx`, `dy` screen pixels.
    pub fn pan(&mut self, dx: i32, dy: i32, cells: (u32, u32), view: (i32, i32)) {
        self.origin.0 = self.origin.0.saturating_add(dx);
        self.origin.1 = self.origin.1.saturating_add(dy);
        self.clamp(cells, view);
    }

    /// Changes the zoom, keeping what is under `anchor` there when possible.
    pub fn zoom_to(&mut self, zoom: i32, anchor: (i32, i32), cells: (u32, u32), view: (i32, i32)) {
        let zoom = zoom.clamp(1, MAX_ZOOM);
        let keep = |origin: i32, anchor: i32| {
            let content = i64::from(origin) + i64::from(anchor);
            let scaled = content * i64::from(zoom) / i64::from(self.zoom);
            i32::try_from(scaled - i64::from(anchor)).unwrap_or(0)
        };
        self.origin = (keep(self.origin.0, anchor.0), keep(self.origin.1, anchor.1));
        self.zoom = zoom;
        self.clamp(cells, view);
    }

    /// The cell under the view pixel `x`, `y`, which may be outside the grid.
    pub fn cell_at(&self, x: i32, y: i32) -> Cell {
        let at = |v: i32, origin: i32| v.saturating_add(origin).div_euclid(self.cell_size());
        (at(x, self.origin.0), at(y, self.origin.1))
    }

    /// The view pixel of the top left corner of `cell`.
    pub fn position(&self, cell: Cell) -> (i32, i32) {
        (
            cell.0 * self.cell_size() - self.origin.0,
            cell.1 * self.cell_size() - self.origin.1,
        )
    }
}
