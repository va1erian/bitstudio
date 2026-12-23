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

use std::fmt::Write as _;

use crate::AssetError;

/// The largest width and height of a map.
const MAX_SIDE: u16 = 256;

/// The largest tile number a map file may name.
const MAX_CELL: u16 = 1023;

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
}

impl Map {
    /// The value of a cell without a tile.
    pub const EMPTY: u16 = 0xFFFF;

    /// An empty map. Sides are brought into 1..=256.
    pub fn new(width: u16, height: u16) -> Map {
        let width = width.clamp(1, MAX_SIDE);
        let height = height.clamp(1, MAX_SIDE);
        Map {
            width,
            height,
            cells: vec![Map::EMPTY; usize::from(width) * usize::from(height)],
            tiles: None,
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

    /// Reads the text form: `map <width> <height>`, then one line per row of
    /// tile numbers, `.` for an empty cell.
    pub fn parse(text: &str) -> Result<Map, AssetError> {
        let text = text.trim_start_matches('\u{feff}');
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(i, line)| (i + 1, line.split('#').next().unwrap_or("").trim()))
            .filter(|(_, line)| !line.is_empty());

        let (number, header) = lines.next().ok_or_else(|| {
            AssetError::at_line(1, "the map is empty; it must start with `map WIDTH HEIGHT`")
        })?;
        let (width, height) = parse_header(number, header)?;
        let mut map = Map::new(width, height);
        map.tiles = tiles_comment(text);

        let mut rows = 0;
        let mut last = number;
        for (number, line) in lines {
            if rows == usize::from(height) {
                let message = format!("the map has more than the {height} rows it declares");
                return Err(AssetError::at_line(number, message));
            }
            let start = rows * usize::from(width);
            parse_row(
                number,
                line,
                &mut map.cells[start..start + usize::from(width)],
            )?;
            rows += 1;
            last = number;
        }
        if rows < usize::from(height) {
            let message = format!("the map ends after {rows} of its {height} rows");
            return Err(AssetError::at_line(last, message));
        }
        Ok(map)
    }

    /// Writes the text form with aligned columns.
    pub fn to_text(&self) -> String {
        let token = |&cell: &u16| match cell {
            Map::EMPTY => ".".to_string(),
            tile => tile.to_string(),
        };
        let column = self.cells.iter().map(|c| token(c).len()).max().unwrap_or(1);
        let mut text = format!("map {} {}\n", self.width, self.height);
        if let Some(path) = self.tiles.as_deref().and_then(Map::tiles_path) {
            let _ = writeln!(text, "# tiles {path}");
        }
        for row in self.cells.chunks(usize::from(self.width.max(1))) {
            for (x, cell) in row.iter().enumerate() {
                let gap = if x == 0 { "" } else { " " };
                // Writing to a `String` cannot fail.
                let _ = write!(text, "{gap}{:>column$}", token(cell));
            }
            text.push('\n');
        }
        text
    }
}

/// The path of the first `# tiles` comment ahead of the rows.
fn tiles_comment(text: &str) -> Option<String> {
    let mut header_seen = false;
    for line in text.lines().map(str::trim) {
        if let Some(comment) = line.strip_prefix('#') {
            let named = comment.trim_start().strip_prefix("tiles ");
            if let Some(path) = named.and_then(Map::tiles_path) {
                return Some(path);
            }
        } else if !line.is_empty() {
            if header_seen {
                break;
            }
            header_seen = true;
        }
    }
    None
}

fn parse_header(number: usize, line: &str) -> Result<(u16, u16), AssetError> {
    let words: Vec<&str> = line.split_whitespace().take(4).collect();
    let side = |word: &str| {
        word.parse::<u16>()
            .ok()
            .filter(|n| (1..=MAX_SIDE).contains(n))
    };
    match words.as_slice() {
        ["map", width, height] => side(width).zip(side(height)).ok_or_else(|| {
            let message = format!("map sides must be 1 to {MAX_SIDE}");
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
            let message =
                format!("`{shown}` is not a tile number (0 to {MAX_CELL}) or `.` for empty");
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
    word.parse().ok().filter(|&n| n <= MAX_CELL)
}
