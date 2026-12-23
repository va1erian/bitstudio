//! Painting the two grids: a cached picture of the tiles, with the hover ghost,
//! selections and scroll bars drawn over it.

use std::cell::{Cell as Shared, RefCell};
use std::rc::Rc;

use xui_core::Theme;
use xui_core::backend::{Canvas, Painter, Rgba};
use xui_core::geometry::Rect;
use xui_core::image::Image;

use super::pane::Pane;
use super::render::{Buffer, Look};
use super::state::State;
use crate::map::{Cell, Stamp, Tool};

/// The largest stamp previewed under the pointer, in screen pixels.
const GHOST_PIXELS: i64 = 2048 * 2048;

/// Where the widget's top left is on the canvas: the grids work in pixels
/// from there.
#[derive(Clone, Copy)]
struct Origin(i32, i32);

impl Origin {
    fn rect(self, r: Rect) -> Rect {
        Rect::new(
            r.left + self.0,
            r.top + self.1,
            r.right + self.0,
            r.bottom + self.1,
        )
    }

    /// Where `image` goes at its own size with its top left at `x`, `y`.
    fn image(self, image: &Image, (x, y): (i32, i32)) -> Rect {
        let (w, h) = (image.width() as i32, image.height() as i32);
        self.rect(Rect::new(x, y, x + w, y + h))
    }
}

/// What a cached picture was made from.
type Key = (u64, i32, (i32, i32), (i32, i32), bool);

#[derive(Default)]
struct Cache {
    picture: Option<(Key, Image)>,
    ghost: Option<(Stamp, (i32, u64, bool), Image)>,
}

fn key(state: &State, pane: &Pane, theme: &Theme) -> Key {
    let camera = pane.camera;
    let view = pane.view();
    (
        state.revision,
        camera.zoom(),
        camera.origin(),
        view,
        theme.is_dark,
    )
}

/// The painter of the map canvas.
pub(super) fn map_painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    let cache = RefCell::new(Cache::default());
    Rc::new(move |canvas: &mut dyn Canvas| {
        let theme = theme.get();
        let Ok(mut state) = state.try_borrow_mut() else {
            return;
        };
        let bounds = canvas.bounds();
        state
            .map
            .resize((bounds.width(), bounds.height()), canvas.dpi());
        let mut cache = cache.borrow_mut();
        let wanted = key(&state, &state.map, &theme);
        if cache.picture.as_ref().is_none_or(|(had, _)| *had != wanted) {
            cache.picture = map_picture(&state, &theme).map(|image| (wanted, image));
        }
        canvas.clear(theme.background);
        let at = Origin(bounds.left, bounds.top);
        if let Some((_, image)) = &cache.picture {
            canvas.draw_image(image, at.image(image, (0, 0)));
        }
        let (w, h) = state.map.view();
        canvas.push_clip(at.rect(Rect::new(0, 0, w, h)));
        overlay(canvas, at, &state, &theme, &mut cache);
        canvas.pop_clip();
        scroll_bars(canvas, at, &state.map, &theme);
    })
}

fn map_picture(state: &State, theme: &Theme) -> Option<Image> {
    let look = Look::new(theme);
    let pane = &state.map;
    let camera = pane.camera;
    let (width, height) = pane.view();
    let mut buffer = Buffer::new(width, height);
    buffer.fill(0, 0, width, height, look.desk, 255);
    buffer.checker(&camera, pane.cells, &look);
    let map = state.editor.document.map();
    let cell = camera.cell_size();
    let first = camera.cell_at(0, 0);
    let last = camera.cell_at(width - 1, height - 1);
    for y in first.1.max(0)..=last.1.min(i32::from(map.height) - 1) {
        for x in first.0.max(0)..=last.0.min(i32::from(map.width) - 1) {
            let Some(tile) = state.editor.document.get((x, y)) else {
                continue;
            };
            if tile != rivet_assets::Map::EMPTY {
                let at = camera.position((x, y));
                let set = state.tiles.as_ref();
                buffer.tile(set, u32::from(tile), at, camera.zoom(), 255, look.missing);
            }
        }
    }
    if state.grid && cell >= 8 {
        buffer.lines(&camera, pane.cells, (1, 1), 1, (look.grid, 70));
    }
    if let Some((columns, rows)) = state.guide.cells() {
        // Every screen boundary faintly, the first screen boldly.
        buffer.lines(&camera, pane.cells, (columns, rows), 1, (look.accent, 150));
        let (x, y) = camera.position((0, 0));
        let (w, h) = (columns as i32 * cell, rows as i32 * cell);
        for (left, top, w, h) in [
            (x, y, w, 2),
            (x, y + h - 2, w, 2),
            (x, y, 2, h),
            (x + w - 2, y, 2, h),
        ] {
            buffer.fill(left, top, w, h, look.accent, 255);
        }
    }
    buffer.into_image()
}

/// The pixel rectangle of the cells from `from` to `to`, both included.
fn cells_rect(pane: &Pane, from: Cell, to: Cell) -> Rect {
    let (left, top) = pane.camera.position(from);
    let (right, bottom) = pane.camera.position((to.0 + 1, to.1 + 1));
    Rect::new(left, top, right, bottom)
}

fn highlight(canvas: &mut dyn Canvas, rect: Rect, theme: &Theme) {
    let accent = theme.accent;
    canvas.fill_rect_rgba(
        rect,
        Rgba {
            r: accent.r,
            g: accent.g,
            b: accent.b,
            a: 36,
        },
    );
    canvas.stroke_rect(rect, accent, 2.0);
}

/// The dragged rectangle, or what a press here would do.
fn overlay(
    canvas: &mut dyn Canvas,
    origin: Origin,
    state: &State,
    theme: &Theme,
    cache: &mut Cache,
) {
    if let Some((from, to)) = state.editor.selection() {
        highlight(canvas, origin.rect(cells_rect(&state.map, from, to)), theme);
        return;
    }
    let Some(hover) = state.hover else {
        return;
    };
    let stamp = &state.editor.stamp;
    let stamps = matches!(state.editor.tool, Tool::Pencil | Tool::Fill);
    let size = if stamps {
        (i32::from(stamp.width()), i32::from(stamp.height()))
    } else {
        (1, 1)
    };
    let end = (hover.0 + size.0 - 1, hover.1 + size.1 - 1);
    let cell = i64::from(state.map.camera.cell_size());
    let area = i64::from(stamp.width()) * i64::from(stamp.height()) * cell * cell;
    if state.editor.tool == Tool::Pencil && !state.editor.is_dragging() && area <= GHOST_PIXELS {
        if let Some(image) = ghost(state, theme, cache) {
            let at = state.map.camera.position(hover);
            canvas.draw_image(image, origin.image(image, at));
        }
    }
    let outline = origin.rect(cells_rect(&state.map, hover, end));
    canvas.stroke_rect(outline, theme.accent, 2.0);
}

/// The stamp, half transparent.
fn ghost<'a>(state: &State, theme: &Theme, cache: &'a mut Cache) -> Option<&'a Image> {
    let stamp = &state.editor.stamp;
    let zoom = state.map.camera.zoom();
    let set = state.tile_sets_loaded;
    let made = (zoom, set, theme.is_dark);
    let fresh = cache
        .ghost
        .as_ref()
        .is_some_and(|(s, had, _)| s == stamp && *had == made);
    if !fresh {
        let cell = state.map.camera.cell_size();
        let width = i32::from(stamp.width()) * cell;
        let height = i32::from(stamp.height()) * cell;
        let mut pixels = vec![0; width as usize * height as usize * 4];
        let tiles = state.tiles.as_ref();
        let look = Look::new(theme);
        for y in 0..i32::from(stamp.height()) {
            for x in 0..i32::from(stamp.width()) {
                let tile = stamp.tile(x, y);
                if tile == rivet_assets::Map::EMPTY {
                    continue;
                }
                let mut one = Buffer::new(cell, cell);
                one.tile(tiles, u32::from(tile), (0, 0), zoom, 255, look.missing);
                one.copy_translucent(&mut pixels, width, (x * cell, y * cell), 160);
            }
        }
        let image = Image::from_rgba(width as u32, height as u32, pixels).ok()?;
        cache.ghost = Some((stamp.clone(), made, image));
    }
    cache.ghost.as_ref().map(|(_, _, image)| image)
}

/// The painter of the tile palette.
pub(super) fn palette_painter(state: Rc<RefCell<State>>, theme: Rc<Shared<Theme>>) -> Painter {
    let cache = RefCell::new(Cache::default());
    Rc::new(move |canvas: &mut dyn Canvas| {
        let theme = theme.get();
        let Ok(mut state) = state.try_borrow_mut() else {
            return;
        };
        let bounds = canvas.bounds();
        let size = (bounds.width(), bounds.height());
        if !state.palette_zoomed {
            let columns = state.palette.cells.0.max(1) as i32;
            // Room is left for the vertical scroll bar a tall sheet brings.
            let room = size.0 - 12 * canvas.dpi() as i32 / 96;
            let zoom = (room / (columns * 8)).max(1);
            let steps = zoom - state.palette.camera.zoom();
            state.palette.zoom_by(steps);
        }
        state.palette.resize(size, canvas.dpi());
        let mut cache = cache.borrow_mut();
        let wanted = key(&state, &state.palette, &theme);
        if cache.picture.as_ref().is_none_or(|(had, _)| *had != wanted) {
            cache.picture = palette_picture(&state, &theme).map(|image| (wanted, image));
        }
        canvas.clear(theme.background);
        let at = Origin(bounds.left, bounds.top);
        if let Some((_, image)) = &cache.picture {
            canvas.draw_image(image, at.image(image, (0, 0)));
        }
        let (w, h) = state.palette.view();
        canvas.push_clip(at.rect(Rect::new(0, 0, w, h)));
        if let Some((a, b)) = state.chosen {
            let from = (a.0.min(b.0), a.1.min(b.1));
            let to = (a.0.max(b.0), a.1.max(b.1));
            highlight(
                canvas,
                at.rect(cells_rect(&state.palette, from, to)),
                &theme,
            );
        }
        canvas.pop_clip();
        scroll_bars(canvas, at, &state.palette, &theme);
    })
}

fn palette_picture(state: &State, theme: &Theme) -> Option<Image> {
    let tiles = state.tiles.as_ref()?;
    let look = Look::new(theme);
    let pane = &state.palette;
    let camera = pane.camera;
    let (width, height) = pane.view();
    let mut buffer = Buffer::new(width, height);
    buffer.fill(0, 0, width, height, look.desk, 255);
    buffer.checker(&camera, pane.cells, &look);
    let first = camera.cell_at(0, 0);
    let last = camera.cell_at(width - 1, height - 1);
    let (columns, rows) = (tiles.columns() as i32, tiles.rows() as i32);
    for y in first.1.max(0)..=last.1.min(rows - 1) {
        for x in first.0.max(0)..=last.0.min(columns - 1) {
            let tile = (y * columns + x) as u32;
            let at = camera.position((x, y));
            buffer.tile(Some(tiles), tile, at, camera.zoom(), 255, look.missing);
        }
    }
    buffer.lines(&camera, pane.cells, (1, 1), 1, (look.grid, 50));
    buffer.into_image()
}

fn scroll_bars(canvas: &mut dyn Canvas, at: Origin, pane: &Pane, theme: &Theme) {
    let bars = pane.bars();
    for (track, horizontal) in [(bars.horizontal, true), (bars.vertical, false)] {
        let Some(track) = track else {
            continue;
        };
        canvas.fill_rect(at.rect(track), theme.scrollbar_track);
        if let Some(thumb) = pane.thumb(track, horizontal) {
            canvas.fill_rounded_rect(at.rect(thumb), 4.0, theme.scrollbar);
        }
    }
    // The corner where the two tracks would meet.
    if bars.horizontal.is_some() && bars.vertical.is_some() {
        let (width, height) = pane.view();
        let (right, bottom) = pane.size();
        let corner = at.rect(Rect::new(width, height, right, bottom));
        canvas.fill_rect(corner, theme.scrollbar_track);
    }
}
