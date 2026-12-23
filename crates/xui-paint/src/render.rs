//! Turning the flattened picture into the pixels on screen.
//!
//! The screen image is more than the picture scaled: it has a checkerboard where
//! the picture is not opaque, a pixel grid when zoomed far in, and an adjustment
//! being previewed. So the canvas builds it here, only the visible window and
//! scaled nearest-neighbour, and draws it 1:1.
//! The cost per frame follows the window, not the picture.

use crate::model::{Bitmap, Damage, Document, TILE, div255};
use crate::viewport::{GRID_ZOOM, TILE_GRID_ZOOM, Viewport};

mod tiles;

pub use tiles::{Tiles, render_tiles};

/// The checkerboard cell edge in view pixels at 96 dpi.
pub const CHECKER: i64 = 8;
/// The two checkerboard greys.
const LIGHT: u8 = 255;
const DARK: u8 = 204;

/// The composite of the visible layers, kept current by dirty rectangles.
#[derive(Default)]
pub struct FlatCache {
    flat: Option<Bitmap>,
}

impl FlatCache {
    /// An empty cache; the first [`FlatCache::update`] builds it.
    pub fn new() -> FlatCache {
        FlatCache::default()
    }

    /// Brings the cache up to date with `doc` given what changed since the last
    /// update, and returns it. A size change or `All` rebuilds it; a rectangle
    /// recomputes only that rectangle.
    pub fn update(&mut self, doc: &Document, damage: Damage) -> &Bitmap {
        let stale = self.flat.as_ref().is_none_or(|f| f.size() != doc.size());
        match (stale, damage) {
            (true, _) => self.flat = Some(doc.flatten()),
            // Same size: recompose in place rather than allocate a new cache.
            (false, Damage::All) => {
                if let Some(flat) = &mut self.flat {
                    doc.flatten_into(flat, doc.bounds());
                }
            }
            (false, Damage::Rect(rect)) => {
                if let Some(flat) = &mut self.flat {
                    doc.flatten_into(flat, rect);
                }
            }
            (false, Damage::None) => {}
        }
        self.flat.get_or_insert_with(|| doc.flatten())
    }

    /// The cached picture, if built.
    pub fn get(&self) -> Option<&Bitmap> {
        self.flat.as_ref()
    }
}

/// The window-sized image: opaque RGBA8, row-major.
#[derive(Debug, PartialEq, Eq)]
pub struct ScreenImage {
    /// Where the image's left edge sits in the view; non-zero when the
    /// picture is centred.
    pub x: i32,
    /// Where the image's top edge sits in the view.
    pub y: i32,
    /// Width in view pixels.
    pub width: u32,
    /// Height in view pixels.
    pub height: u32,
    /// `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

/// A preview applied to the pixels being drawn: `(picture x, picture y,
/// pixel)` in, the pixel to show out. The adjustment dialogs use it so a
/// slider drag costs the window, not the layer, and the document is never
/// touched.
pub type Tweak<'a> = &'a dyn Fn(i32, i32, [u8; 4]) -> [u8; 4];

/// The lines drawn over the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grids {
    /// Between pixels, shown from [`GRID_ZOOM`].
    pub pixels: bool,
    /// Between [`TILE`]-sided tiles, shown from [`TILE_GRID_ZOOM`].
    pub tiles: bool,
}

/// The line that starts at a row or column of the screen image.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    None,
    Pixel,
    Tile,
}

impl Line {
    /// The line between picture positions `before` and `here`, which are next
    /// to each other on screen.
    fn between(before: i32, here: i32, grids: Grids) -> Line {
        if before == here {
            Line::None
        } else if grids.tiles && before.div_euclid(TILE) != here.div_euclid(TILE) {
            Line::Tile
        } else if grids.pixels {
            Line::Pixel
        } else {
            Line::None
        }
    }

    /// `color` under this line.
    fn over(self, color: u8, bright: bool) -> u8 {
        let mix = |line: u16, of: u16| ((u16::from(color) * (4 - of) + line * of) / 4) as u8;
        match self {
            Line::None => color,
            // A mid-grey line that shows on both light and dark pixels.
            Line::Pixel => mix(128, 2),
            // Against the pixel, so that it also stands out from the other grid.
            Line::Tile => mix(if bright { 0 } else { 255 }, 3),
        }
    }
}

/// Whether a colour is nearer to white than to black.
fn is_bright([r, g, b, _]: [u8; 4]) -> bool {
    // The weights of ITU-R BT.601 luma, in parts of 1000.
    u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 > 127_500
}

/// How the screen image is drawn besides the zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The grids that are on.
    pub grids: Grids,
    /// The checkerboard cell edge in view pixels.
    pub checker: i32,
}

/// `pixel` as it looks in front of a light or a dark checkerboard cell.
fn over_checker([r, g, b, a]: [u8; 4], light: bool) -> [u8; 4] {
    if a == 255 {
        return [r, g, b, 255];
    }
    let grey = u32::from(if light { LIGHT } else { DARK });
    let a = u32::from(a);
    let mix = |c: u8| div255(u32::from(c) * a + grey * (255 - a)) as u8;
    [mix(r), mix(g), mix(b), 255]
}

/// Renders the part of `flat` that `viewport` shows in a `view`-sized node, at
/// most one image pixel per view pixel. `None` when nothing is visible (an empty
/// view).
pub fn render_at(
    flat: &Bitmap,
    viewport: &Viewport,
    view: (i32, i32),
    look: Look,
    tweak: Option<Tweak<'_>>,
) -> Option<ScreenImage> {
    let Look { grids, checker } = look;
    let cell_edge = i64::from(checker.max(1));
    let (content_w, content_h) = viewport.content_size(flat.size());
    let (ox, oy) = viewport.origin();
    // A negative origin is the margin a centred picture leaves.
    let (off_x, off_y) = (ox.min(0).saturating_neg(), oy.min(0).saturating_neg());
    let width = view
        .0
        .saturating_sub(off_x)
        .min(content_w.saturating_sub(ox.max(0)));
    let height = view
        .1
        .saturating_sub(off_y)
        .min(content_h.saturating_sub(oy.max(0)));
    if width <= 0 || height <= 0 {
        return None;
    }
    let last = (flat.width() as i32 - 1, flat.height() as i32 - 1);
    // Which picture column each image column samples.
    let cols: Vec<i32> = (0..width)
        .map(|x| viewport.to_doc(x + off_x, 0).0.clamp(0, last.0))
        .collect();
    let shown = Grids {
        pixels: grids.pixels && viewport.zoom() >= GRID_ZOOM,
        tiles: grids.tiles && viewport.zoom() >= TILE_GRID_ZOOM,
    };
    let column = |x: i32| viewport.to_doc(x + off_x, 0).0;
    let row = |y: i32| viewport.to_doc(0, y + off_y).1;
    let col_lines: Vec<Line> = (0..width)
        .map(|x| Line::between(column(x - 1), column(x), shown))
        .collect();

    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    for (y, out_row) in rgba.chunks_exact_mut(width as usize * 4).enumerate() {
        let y = y as i32;
        let src_y = viewport.to_doc(0, y + off_y).1.clamp(0, last.1);
        let src = flat.row(src_y, 0, flat.width() as usize);
        let row_line = Line::between(row(y - 1), row(y), shown);
        // The checkerboard moves with the picture.
        let checker_row = (i64::from(y) + i64::from(oy.max(0))).div_euclid(cell_edge);
        for (x, out) in out_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let at = cols[x] as usize * 4;
            let mut pixel = [src[at], src[at + 1], src[at + 2], src[at + 3]];
            if let Some(tweak) = tweak
                && pixel[3] != 0
            {
                pixel = tweak(cols[x], src_y, pixel);
            }
            let cell = (x as i64 + i64::from(ox.max(0))).div_euclid(cell_edge) + checker_row;
            *out = over_checker(pixel, cell & 1 == 0);
            let line = row_line.max(col_lines[x]);
            let bright = is_bright(*out);
            for c in &mut out[..3] {
                *c = line.over(*c, bright);
            }
        }
    }
    Some(ScreenImage {
        x: off_x,
        y: off_y,
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests;
