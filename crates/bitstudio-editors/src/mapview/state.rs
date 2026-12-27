//! Everything the map view shows: the editor, the tile set and the two grids.

use std::path::PathBuf;

use super::file::{MapFile, load_tiles};
use super::level::Level;
use super::pane::{CellEvent, Pane};
use crate::map::{Camera, Cell, Editor, Stamp, TileSet, Tool};
use crate::widgets::Pointer;

/// A screen size, drawn as an outline over the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Guide {
    /// No outline.
    None,
    /// 40x28 cells: Mega Drive and PC.
    #[default]
    Wide,
    /// 32x28 cells: Super Nintendo.
    Narrow,
}

impl Guide {
    /// Every choice, in list order.
    pub const ALL: [Guide; 3] = [Guide::Wide, Guide::Narrow, Guide::None];

    /// The name in the list.
    pub fn label(self) -> &'static str {
        match self {
            Guide::Wide => "Screen 40x28 (Mega Drive, PC)",
            Guide::Narrow => "Screen 32x28 (Super Nintendo)",
            Guide::None => "No screen outline",
        }
    }

    /// The screen of the Mega Drive and the PC.
    pub(super) const SCREEN: (i32, i32) = (320, 224);

    /// The outline's size in pixels.
    pub fn pixels(self) -> Option<(i32, i32)> {
        match self {
            Guide::Wide => Some(Guide::SCREEN),
            Guide::Narrow => Some((256, 224)),
            Guide::None => None,
        }
    }
}

pub(super) struct State {
    pub root: PathBuf,
    pub editor: Editor,
    pub level: Level,
    pub tiles: Option<TileSet>,
    /// What `tiles` was read from: the name, and the side of a tile.
    tiles_from: (Option<String>, u16),
    /// Counts tile set loads, so pictures of the old set are not reused.
    pub tile_sets_loaded: u64,
    pub map: Pane,
    pub palette: Pane,
    /// Whether the map has had its opening zoom.
    pub map_fitted: bool,
    /// Whether the user has zoomed the palette; until then it fits its width.
    pub palette_zoomed: bool,
    /// The palette's selection: the cells where the drag began and ended.
    pub chosen: Option<(Cell, Cell)>,
    choosing: bool,
    pub hover: Option<Cell>,
    pub grid: bool,
    pub guide: Guide,
    /// Changes whenever the cached map or palette picture is stale.
    pub revision: u64,
    /// A problem to show in the status bar.
    pub message: Option<String>,
}

impl State {
    pub(super) fn new(file: &MapFile, dpi: u32) -> State {
        let zoom = (3 * dpi.max(96) / 96) as i32;
        let cells = (u32::from(file.map.width), u32::from(file.map.height));
        let mut state = State {
            root: file.root.clone(),
            editor: Editor::new(file.map.clone()),
            level: Level::new(&file.root),
            tiles: None,
            tiles_from: (None, file.map.block),
            tile_sets_loaded: 0,
            map: Pane::new(Camera::new(zoom, file.map.block, true), cells),
            palette: Pane::new(Camera::new(zoom, file.map.block, false), (0, 0)),
            map_fitted: false,
            palette_zoomed: false,
            chosen: None,
            choosing: false,
            hover: None,
            grid: true,
            guide: Guide::default(),
            revision: 0,
            message: None,
        };
        state.reload_tiles();
        if state.tiles.is_some() {
            state.chosen = Some(((0, 0), (0, 0)));
        }
        state
    }

    /// Reads the tile set the map names now.
    pub(super) fn reload_tiles(&mut self) {
        let map = self.editor.document.map();
        let (named, side) = (map.tiles.clone(), map.block);
        let loaded = named
            .as_deref()
            .map(|name| load_tiles(&self.root, name, side));
        self.tiles_from = (named, side);
        self.map.camera.set_side(side);
        self.palette.camera.set_side(side);
        (self.tiles, self.message) = match loaded {
            Some(Ok(tiles)) => (Some(tiles), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, Some("Choose a tile set to draw with".to_string())),
        };
        self.palette.cells = self
            .tiles
            .as_ref()
            .map_or((0, 0), |set| (set.columns(), set.rows()));
        self.tile_sets_loaded += 1;
        self.revision += 1;
    }

    /// Follows the document after it changed size or tile set.
    pub(super) fn follow_document(&mut self) {
        let map = self.editor.document.map();
        self.map.cells = (u32::from(map.width), u32::from(map.height));
        if (&map.tiles, map.block) != (&self.tiles_from.0, self.tiles_from.1) {
            self.reload_tiles();
        }
        self.revision += 1;
    }

    /// On the first paint, lowers the zoom until a whole screen outline fits
    /// in `size`.
    pub(super) fn fit_screen(&mut self, size: (i32, i32)) {
        if std::mem::replace(&mut self.map_fitted, true) {
            return;
        }
        if let Some((width, height)) = self.guide.pixels() {
            let fits = (size.0 / width).min(size.1 / height).max(1);
            let steps = fits.min(self.map.camera.zoom()) - self.map.camera.zoom();
            self.map.zoom_by(steps);
        }
    }

    pub(super) fn set_tool(&mut self, tool: Tool) {
        self.finish_drag();
        self.editor.tool = tool;
        self.revision += 1;
    }

    pub(super) fn canvas_pointer(&mut self, pointer: Pointer) {
        let before = self.map.camera;
        let event = self.map.handle(pointer);
        if self.editor.tool.is_for_level() {
            self.level_pointer(event);
        }
        match event {
            CellEvent::Press(cell, button) => {
                if !self.editor.tool.is_for_level() {
                    self.editor.press(cell, button);
                }
                self.hover = Some(cell);
                self.revision += 1;
            }
            CellEvent::Move(cell) => {
                let moved = self.hover != Some(cell);
                self.hover = Some(cell);
                if moved && self.editor.is_dragging() {
                    self.editor.drag_to(cell);
                    self.revision += 1;
                }
            }
            CellEvent::Release => self.finish_drag(),
            CellEvent::Leave => self.hover = None,
            CellEvent::View => {}
        }
        if self.map.camera != before {
            self.revision += 1;
        }
    }

    /// Ends a drag on the map, as a release does.
    pub(super) fn finish_drag(&mut self) {
        self.finish_level_drag();
        if !self.editor.is_dragging() {
            return;
        }
        let before = self.editor.stamp.clone();
        self.editor.release();
        // A stamp picked from the map is not a selection of the palette.
        if self.editor.stamp != before {
            self.chosen = None;
        }
        self.revision += 1;
    }

    /// Zooms the palette by `steps`, which then keeps its zoom.
    pub(super) fn zoom_palette(&mut self, steps: i32) {
        self.palette_zoomed = true;
        self.palette.zoom_by(steps);
        self.revision += 1;
    }

    /// Lets the palette follow the width of its panel again.
    pub(super) fn fit_palette(&mut self) {
        self.palette_zoomed = false;
        self.revision += 1;
    }

    pub(super) fn palette_pointer(&mut self, pointer: Pointer) {
        let before = self.palette.camera;
        if matches!(pointer, Pointer::Wheel { modifiers, .. } if modifiers.ctrl) {
            self.palette_zoomed = true;
        }
        match self.palette.handle(pointer) {
            CellEvent::Press(cell, _) => {
                if self.in_palette(cell) {
                    self.choosing = true;
                    self.choose(cell, cell);
                }
            }
            CellEvent::Move(cell) => {
                if self.choosing
                    && let Some((start, _)) = self.chosen
                {
                    self.choose(start, self.inside_palette(cell));
                }
            }
            CellEvent::Release => self.choosing = false,
            CellEvent::Leave | CellEvent::View => {}
        }
        if self.palette.camera != before {
            self.revision += 1;
        }
    }

    fn in_palette(&self, (x, y): Cell) -> bool {
        let (columns, rows) = self.palette.cells;
        (0..columns as i32).contains(&x) && (0..rows as i32).contains(&y)
    }

    fn inside_palette(&self, (x, y): Cell) -> Cell {
        let (columns, rows) = self.palette.cells;
        (
            x.clamp(0, columns.saturating_sub(1) as i32),
            y.clamp(0, rows.saturating_sub(1) as i32),
        )
    }

    /// Makes the stamp of the palette rectangle from `start` to `end`.
    fn choose(&mut self, start: Cell, end: Cell) {
        let columns = self.palette.cells.0 as i32;
        let (left, right) = (start.0.min(end.0), start.0.max(end.0));
        let (top, bottom) = (start.1.min(end.1), start.1.max(end.1));
        let tiles = (top..=bottom)
            .flat_map(|y| (left..=right).map(move |x| y * columns + x))
            // A number too large for a map becomes an empty cell.
            .map(|number| u16::try_from(number).unwrap_or(u16::MAX))
            .collect();
        let width = (right - left + 1) as u16;
        let height = (bottom - top + 1) as u16;
        if let Some(stamp) = Stamp::new(width, height, tiles) {
            self.editor.stamp = stamp;
            self.chosen = Some((start, end));
            if matches!(self.editor.tool, Tool::Eraser | Tool::Picker) {
                self.editor.tool = Tool::Pencil;
            }
            self.revision += 1;
        }
    }
}
