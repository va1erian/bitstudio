//! Playfield tile maps and their text form.
//!
//! ```text
//! map 3 2
//! # comments and blank lines are allowed
//! 1 .  12
//! .  2  3
//! ```
//!
//! A comment `# tiles gfx/bricks.png` before the first row names the tile set
//! the map is drawn with, relative to the project. The compiler ignores it;
//! the editor shows the map with it.
//!
//! Two more comments of this kind are for the editor alone: `# block 64` says
//! that a cell is a square of 64 pixels of the tile set, for games whose maps
//! are made of blocks, and `# snap 16` how far apart things are placed.
//!
//! Below the rows stand the things of the level; see [`Thing`]:
//!
//! ```text
//! margin 48
//! thing drone 456 184 reach=24
//! ```
//!
//! Comments are kept by [`Map::notes`], so that writing a map back does not
//! lose them.

mod notes;
mod things;

pub use notes::MapNotes;
use notes::RowNote;
pub use things::{Life, MAX_MARGIN, MAX_PLACE, MAX_THINGS, Thing, ThingSpec, words};

use std::fmt::Write as _;

use crate::AssetError;

/// The largest width of a map: a level that is passed from left to right is long. A thing can
/// still be anywhere in one of tiles.
pub const MAX_MAP_WIDTH: u16 = 1024;

/// The largest height of a map. The Super Nintendo notes the cells of a column one by one, and
/// its list has room for as many (`CELLS` in `rivet-w65816/src/runtime/vars.s`).
pub const MAX_MAP_HEIGHT: u16 = 256;

/// The side of a tile, which a cell is unless the map says otherwise.
const TILE: u16 = 8;

/// How far beyond the screen things live, unless the map says otherwise: no
/// picture is larger, so none is seen to come or go.
const MARGIN: u16 = 64;

/// A playfield tile map: tile numbers row by row, [`Map::EMPTY`] for none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    /// Width in cells.
    pub width: u16,
    /// Height in cells.
    pub height: u16,
    /// `width * height` tile numbers, row by row.
    pub cells: Vec<u16>,
    /// The picture the map's tiles come from, relative to the project, with
    /// `/` separators. Kept as a `# tiles` comment; see [`Map::tiles_path`].
    pub tiles: Option<String>,
    /// The side of a cell in pixels of the tile set, one of [`Map::BLOCKS`].
    /// Kept as a `# block` comment.
    pub block: u16,
    /// The grid the editor places things on, in pixels: one of [`Map::SNAPS`].
    /// Kept as a `# snap` comment.
    pub snap: u16,
    /// How many pixels beyond the edges of the screen things live, at most
    /// [`MAX_MARGIN`].
    pub margin: u16,
    /// What is placed in the level, in the order of the file.
    pub things: Vec<Thing>,
    /// The file's comments and blank lines.
    pub notes: MapNotes,
}

impl Map {
    /// The value of a cell without a tile.
    pub const EMPTY: u16 = 0xFFFF;

    /// The largest tile number a map file may name: that of the last tile in
    /// the largest picture, which is 1024 by 1024 pixels.
    pub const MAX_CELL: u16 = 128 * 128 - 1;

    /// The sides a cell can have.
    pub const BLOCKS: [u16; 4] = [TILE, 16, 32, 64];

    /// The grids things can be placed on.
    pub const SNAPS: [u16; 5] = [1, 4, 8, 16, 32];

    /// An empty map. Its sides are brought into 1..=[`MAX_MAP_WIDTH`] and 1..=[`MAX_MAP_HEIGHT`].
    pub fn new(width: u16, height: u16) -> Map {
        let width = width.clamp(1, MAX_MAP_WIDTH);
        let height = height.clamp(1, MAX_MAP_HEIGHT);
        Map {
            width,
            height,
            cells: vec![Map::EMPTY; usize::from(width) * usize::from(height)],
            tiles: None,
            block: TILE,
            snap: TILE,
            margin: MARGIN,
            things: Vec::new(),
            notes: MapNotes::default(),
        }
    }

    /// `path` in the form [`Map::tiles`] keeps it, or `None` when it cannot be
    /// kept: it must be relative, must not leave the project with `..`, and
    /// must fit on one comment line.
    pub fn tiles_path(path: &str) -> Option<String> {
        let path = path.trim().replace('\\', "/");
        let inside = !path.is_empty()
            && !path.starts_with('/')
            && !path.contains(':')
            && !path.chars().any(char::is_control)
            && path.split('/').all(|part| part != "..");
        inside.then_some(path)
    }

    /// The cell at `x`, `y`, or `None` outside the map.
    pub fn get(&self, x: u16, y: u16) -> Option<u16> {
        self.cells.get(self.index(x, y)?).copied()
    }

    /// Sets the cell at `x`, `y`; returns `false` outside the map.
    pub fn set(&mut self, x: u16, y: u16, tile: u16) -> bool {
        let cell = self.index(x, y).and_then(|i| self.cells.get_mut(i));
        cell.map(|cell| *cell = tile).is_some()
    }

    fn index(&self, x: u16, y: u16) -> Option<usize> {
        (x < self.width && y < self.height)
            .then(|| usize::from(y) * usize::from(self.width) + usize::from(x))
    }

    /// The map cut or grown to another size, keeping what fits from the top
    /// left. Things beyond its new edges go. Sides are brought into
    /// 1..=[`MAX_MAP_WIDTH`] and 1..=[`MAX_MAP_HEIGHT`].
    #[must_use]
    pub fn resized(&self, width: u16, height: u16) -> Map {
        let empty = Map::new(width, height);
        let mut next = Map {
            tiles: self.tiles.clone(),
            block: self.block,
            snap: self.snap,
            margin: self.margin,
            notes: self.notes.resized(empty.height),
            ..empty
        };
        for y in 0..next.height.min(self.height) {
            for x in 0..next.width.min(self.width) {
                next.set(x, y, self.get(x, y).unwrap_or(Map::EMPTY));
            }
        }
        // A wide map of large blocks has more pixels than an `i16` can count.
        let end = |side: u16| i32::from(side) * i32::from(self.block);
        let (right, bottom) = (end(next.width), end(next.height));
        let inside = |thing: &&Thing| i32::from(thing.x) < right && i32::from(thing.y) < bottom;
        next.things = self.things.iter().filter(inside).cloned().collect();
        next
    }

    /// Reads the text form: `map <width> <height>`, one line per row of tile
    /// numbers, `.` for an empty cell, and then the things.
    pub fn parse(text: &str) -> Result<Map, AssetError> {
        Map::parse_with_lines(text).map(|(map, _)| map)
    }

    /// [`Map::parse`], with the line of the file each thing is on, counted
    /// from 1, for messages about them.
    pub fn parse_with_lines(text: &str) -> Result<(Map, Vec<usize>), AssetError> {
        let text = text.trim_start_matches('\u{feff}');
        let mut map: Option<Map> = None;
        // Comment and blank lines that wait for the line they stand above.
        let mut above = Vec::new();
        let mut hints = Hints::default();
        let mut lines = Vec::new();
        let mut margin = None;
        let mut rows = 0;
        let mut last = 1;
        for (i, line) in text.lines().enumerate() {
            let number = i + 1;
            let (content, end) = split_comment(line);
            if content.is_empty() {
                if rows > 0 || !hints.take(line) {
                    above.push(line.to_string());
                }
                continue;
            }
            last = number;
            let Some(map) = map.as_mut() else {
                let (width, height) = parse_header(number, content)?;
                let mut new = Map::new(width, height);
                new.notes.header = std::mem::take(&mut above);
                new.notes.header_end = end.to_string();
                map = Some(new);
                continue;
            };
            let mut note = || RowNote {
                above: std::mem::take(&mut above),
                end: end.to_string(),
            };
            let (width, height) = (usize::from(map.width), map.height);
            if rows < usize::from(height) {
                parse_row(number, content, &mut map.cells[rows * width..][..width])?;
                map.notes.rows.push(note());
                rows += 1;
            } else if content.split_whitespace().next() == Some("margin") {
                if margin.is_some() {
                    return Err(AssetError::at_line(number, "the margin is there twice"));
                }
                margin = Some(things::parse_margin(number, content)?);
                if !end.is_empty() {
                    above.push(end.trim_start().to_string());
                }
            } else if content.split_whitespace().next() == Some("thing") {
                if map.things.len() == MAX_THINGS {
                    let message = format!("a map has at most {MAX_THINGS} things");
                    return Err(AssetError::at_line(number, message));
                }
                let thing = Thing::parse(number, content)?;
                map.things.push(Thing {
                    note: note(),
                    ..thing
                });
                lines.push(number);
            } else {
                let message = format!("the map has more than the {height} rows it declares");
                return Err(AssetError::at_line(number, message));
            }
        }
        let mut map = map.ok_or_else(|| {
            AssetError::at_line(1, "the map is empty; it must start with `map WIDTH HEIGHT`")
        })?;
        if rows < usize::from(map.height) {
            let height = map.height;
            let message = format!("the map ends after {rows} of its {height} rows");
            return Err(AssetError::at_line(last, message));
        }
        map.tiles = hints.tiles;
        map.block = hints.block.unwrap_or(map.block);
        map.snap = hints.snap.unwrap_or(map.snap);
        map.margin = margin.unwrap_or(map.margin);
        map.notes.end = above;
        map.notes.trim();
        Ok((map, lines))
    }

    /// Writes the text form with aligned columns.
    pub fn to_text(&self) -> String {
        let token = |&cell: &u16| match cell {
            Map::EMPTY => ".".to_string(),
            tile => tile.to_string(),
        };
        let column = self.cells.iter().map(|c| token(c).len()).max().unwrap_or(1);
        let mut text = String::new();
        push_lines(&mut text, &self.notes.header);
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            text,
            "map {} {}{}",
            self.width, self.height, self.notes.header_end
        );
        if let Some(path) = self.tiles.as_deref().and_then(Map::tiles_path) {
            let _ = writeln!(text, "# tiles {path}");
        }
        for (name, side) in [("block", self.block), ("snap", self.snap)] {
            if side != TILE {
                let _ = writeln!(text, "# {name} {side}");
            }
        }
        let width = usize::from(self.width.max(1));
        for (y, row) in self.cells.chunks(width).enumerate() {
            let note = self.notes.rows.get(y);
            push_lines(&mut text, note.map_or(&[], |note| &note.above));
            for (x, cell) in row.iter().enumerate() {
                let gap = if x == 0 { "" } else { " " };
                let _ = write!(text, "{gap}{:>column$}", token(cell));
            }
            text.push_str(note.map_or("", |note| &note.end));
            text.push('\n');
        }
        if self.margin != MARGIN {
            let _ = writeln!(text, "margin {}", self.margin);
        }
        for thing in &self.things {
            push_lines(&mut text, &thing.note.above);
            let _ = writeln!(text, "{thing}{}", thing.note.end);
        }
        push_lines(&mut text, &self.notes.end);
        text
    }
}

fn push_lines(text: &mut String, lines: &[String]) {
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
}

/// What the comments ahead of the rows tell the editor.
#[derive(Default)]
struct Hints {
    tiles: Option<String>,
    block: Option<u16>,
    snap: Option<u16>,
}

impl Hints {
    /// Whether `line` is one of these comments, and the first of its kind.
    fn take(&mut self, line: &str) -> bool {
        let comment = line.trim().strip_prefix('#').map(str::trim_start);
        let Some((name, value)) = comment.and_then(|c| c.split_once(' ')) else {
            return false;
        };
        let side = |known: &[u16]| value.trim().parse().ok().filter(|n| known.contains(n));
        match name {
            "tiles" => first(&mut self.tiles, Map::tiles_path(value)),
            "block" => first(&mut self.block, side(&Map::BLOCKS)),
            "snap" => first(&mut self.snap, side(&Map::SNAPS)),
            _ => false,
        }
    }
}

/// Puts `found` where nothing is yet, and says whether it did.
fn first<T>(slot: &mut Option<T>, found: Option<T>) -> bool {
    let takes = slot.is_none() && found.is_some();
    if takes {
        *slot = found;
    }
    takes
}

/// The content of a line, and the comment behind it with the space ahead of
/// it. A `#` inside a `"text"` begins none.
fn split_comment(line: &str) -> (&str, &str) {
    let mut quoted = false;
    let hash = line.bytes().position(|byte| {
        quoted ^= byte == b'"';
        byte == b'#' && !quoted
    });
    let content = &line[..hash.unwrap_or(line.len())];
    let end = content.trim_end().len();
    (content.trim(), hash.map_or("", |_| &line[end..]))
}

fn parse_header(number: usize, line: &str) -> Result<(u16, u16), AssetError> {
    let words: Vec<&str> = line.split_whitespace().take(4).collect();
    let side = |word: &str, most| word.parse::<u16>().ok().filter(|n| (1..=most).contains(n));
    match words.as_slice() {
        ["map", width, height] => side(width, MAX_MAP_WIDTH)
            .zip(side(height, MAX_MAP_HEIGHT))
            .ok_or_else(|| {
                let message = format!(
                    "a map is 1 to {MAX_MAP_WIDTH} cells wide and 1 to {MAX_MAP_HEIGHT} high"
                );
                AssetError::at_line(number, message)
            }),
        _ => Err(AssetError::at_line(number, "expected `map WIDTH HEIGHT`")),
    }
}

fn parse_row(number: usize, line: &str, row: &mut [u16]) -> Result<(), AssetError> {
    let width = row.len();
    let mut words = line.split_whitespace();
    for (x, cell) in row.iter_mut().enumerate() {
        let word = words.next().ok_or_else(|| {
            let message = format!("this row has {x} cells; the map is {width} wide");
            AssetError::at_line(number, message)
        })?;
        *cell = parse_cell(word).ok_or_else(|| {
            let shown: String = word.chars().take(20).collect();
            let message = format!(
                "`{shown}` is not a tile number (0 to {}) or `.` for empty",
                Map::MAX_CELL
            );
            AssetError::at_line(number, message)
        })?;
    }
    if words.next().is_some() {
        let message = format!("this row has more than the map's {width} cells");
        return Err(AssetError::at_line(number, message));
    }
    Ok(())
}

fn parse_cell(word: &str) -> Option<u16> {
    if word == "." {
        return Some(Map::EMPTY);
    }
    if !word.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    word.parse().ok().filter(|&n| n <= Map::MAX_CELL)
}
