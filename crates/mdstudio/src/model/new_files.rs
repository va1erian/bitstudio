//! Empty pictures and maps.

use super::files;
use rivet_assets::{Map, Picture};
use std::path::Path;

/// The largest side of a new picture, and of a new map in cells.
const PICTURE_SIDE: u32 = 1024;
const MAP_SIDE: u32 = 256;

/// Creates a transparent picture.
///
/// # Errors
///
/// When the size is out of range or the file exists or cannot be written.
pub fn picture(root: &Path, name: &str, width: u32, height: u32) -> Result<(), String> {
    let side = |n: u32| (1..=PICTURE_SIDE).contains(&n);
    if !side(width) || !side(height) {
        return Err(format!("a picture side is 1 to {PICTURE_SIDE} pixels"));
    }
    let pixels = vec![[0; 4]; (width * height) as usize];
    let picture = Picture {
        width,
        height,
        pixels,
    };
    let bytes = picture.encode_png().map_err(|e| e.to_string())?;
    files::create(root, name, &bytes)
}

/// Creates an empty map, noting the tile set it is drawn with in the comment
/// the map editor reads.
///
/// # Errors
///
/// When the size is out of range or the file exists or cannot be written.
pub fn map(root: &Path, name: &str, width: u32, height: u32, tiles: &str) -> Result<(), String> {
    let side = |n: u32| {
        u16::try_from(n)
            .ok()
            .filter(|_| (1..=MAP_SIDE).contains(&n))
            .ok_or(format!("a map side is 1 to {MAP_SIDE} cells"))
    };
    let mut text = Map::new(side(width)?, side(height)?).to_text();
    if !tiles.trim().is_empty() {
        let tiles = files::clean_name(tiles)?;
        let after_header = text.find('\n').map_or(text.len(), |i| i + 1);
        text.insert_str(after_header, &format!("# tiles {tiles}\n"));
    }
    files::create(root, name, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;

    #[test]
    fn new_assets_can_be_read_back() {
        let folder = TempFolder::new("assets");
        let root = folder.path();
        picture(root, "a.png", 16, 8).unwrap();
        let read = Picture::decode_png(&std::fs::read(root.join("a.png")).unwrap()).unwrap();
        assert_eq!((read.width, read.height), (16, 8));
        map(root, "a.map", 3, 2, "gfx\\t.png").unwrap();
        let text = std::fs::read_to_string(root.join("a.map")).unwrap();
        assert_eq!(text.lines().nth(1), Some("# tiles gfx/t.png"));
        assert_eq!(Map::parse(&text).unwrap().width, 3);
        assert!(picture(root, "b.png", 0, 8).is_err());
        assert!(map(root, "b.map", 257, 2, "").is_err());
    }
}
