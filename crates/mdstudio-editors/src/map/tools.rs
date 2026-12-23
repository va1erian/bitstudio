//! What each tool does to a document.

use rivet_assets::Map;

use super::{Cell, Document, Stamp};

/// The cells from `from` to `to`, both included (Bresenham).
pub(super) fn line(from: Cell, to: Cell) -> Vec<Cell> {
    let (mut x, mut y) = from;
    let (dx, dy) = ((to.0 - x).abs(), -(to.1 - y).abs());
    let (sx, sy) = ((to.0 - x).signum(), (to.1 - y).signum());
    let mut error = dx + dy;
    let mut cells = vec![from];
    while (x, y) != to {
        let twice = 2 * error;
        if twice >= dy {
            error += dy;
            x += sx;
        }
        if twice <= dx {
            error += dx;
            y += sy;
        }
        cells.push((x, y));
    }
    cells
}

/// Stamps along the line from `from` to `to`. Stamps sit on a grid of their own
/// size starting at `origin`, the cell the stroke began on, so dragging lays
/// the pattern side by side instead of smearing it.
pub(super) fn pencil(doc: &mut Document, stamp: &Stamp, origin: Cell, from: Cell, to: Cell) {
    let (w, h) = (i32::from(stamp.width()), i32::from(stamp.height()));
    for (x, y) in line(from, to) {
        let left = origin.0 + (x - origin.0).div_euclid(w) * w;
        let top = origin.1 + (y - origin.1).div_euclid(h) * h;
        for dy in 0..h {
            for dx in 0..w {
                doc.paint((left + dx, top + dy), stamp.tile(dx, dy));
            }
        }
    }
}

/// The rectangle with `a` and `b` as opposite corners: top left and bottom
/// right, both inside.
pub(super) fn corners(a: Cell, b: Cell) -> (Cell, Cell) {
    ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
}

/// Fills a rectangle with the pattern, starting at its top left.
pub(super) fn rectangle(doc: &mut Document, stamp: &Stamp, a: Cell, b: Cell) {
    let ((left, top), (right, bottom)) = corners(a, b);
    let (width, height) = (i32::from(doc.map().width), i32::from(doc.map().height));
    for y in top.max(0)..=bottom.min(height - 1) {
        for x in left.max(0)..=right.min(width - 1) {
            doc.paint((x, y), stamp.tile(x - left, y - top));
        }
    }
}

/// Fills the region of equal tiles joined edge to edge around `at`, with the
/// pattern anchored at `at`.
pub(super) fn flood(doc: &mut Document, stamp: &Stamp, at: Cell) {
    let Some(target) = doc.get(at) else {
        return;
    };
    let width = i32::from(doc.map().width);
    let mut seen = vec![false; doc.map().cells.len()];
    let mut pending = vec![at];
    while let Some((x, y)) = pending.pop() {
        if doc.get((x, y)) != Some(target) {
            continue;
        }
        // `get` succeeded, so the cell is inside the map.
        let Some(seen) = usize::try_from(y * width + x)
            .ok()
            .and_then(|i| seen.get_mut(i))
        else {
            continue;
        };
        if std::mem::replace(seen, true) {
            continue;
        }
        doc.paint((x, y), stamp.tile(x - at.0, y - at.1));
        pending.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
    }
}

/// The tiles of a rectangle of the map as a stamp; `None` if it lies wholly
/// outside the map.
pub(super) fn pick(doc: &Document, a: Cell, b: Cell) -> Option<Stamp> {
    let ((left, top), (right, bottom)) = corners(a, b);
    let (width, height) = (i32::from(doc.map().width), i32::from(doc.map().height));
    let (left, top) = (left.max(0), top.max(0));
    let (right, bottom) = (right.min(width - 1), bottom.min(height - 1));
    let w = u16::try_from(right - left + 1).ok()?;
    let h = u16::try_from(bottom - top + 1).ok()?;
    let tiles = (top..=bottom)
        .flat_map(|y| (left..=right).map(move |x| (x, y)))
        .map(|cell| doc.get(cell).unwrap_or(Map::EMPTY))
        .collect();
    Stamp::new(w, h, tiles)
}
