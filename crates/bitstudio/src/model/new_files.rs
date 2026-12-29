//! Empty pictures, maps, levels and meshes.

use super::files;
use rivet_assets::{MAX_MAP_HEIGHT, MAX_MAP_WIDTH, Map, Picture};
use rivet_space::figure::Figure;
use rivet_space::{Level, Mesh};
use std::path::Path;

/// The largest side of a new picture.
const PICTURE_SIDE: u32 = 1024;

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
    let side = |n: u32, most: u16| {
        u16::try_from(n)
            .ok()
            .filter(|n| (1..=most).contains(n))
            .ok_or(format!(
                "a map is 1 to {MAX_MAP_WIDTH} cells wide and 1 to {MAX_MAP_HEIGHT} high"
            ))
    };
    let mut text = Map::new(side(width, MAX_MAP_WIDTH)?, side(height, MAX_MAP_HEIGHT)?).to_text();
    if !tiles.trim().is_empty() {
        let tiles = files::clean_name(tiles)?;
        let after_header = text.find('\n').map_or(text.len(), |i| i + 1);
        text.insert_str(after_header, &format!("# tiles {tiles}\n"));
    }
    files::create(root, name, text.as_bytes())
}

/// Creates a level with nothing but light and a backdrop.
///
/// # Errors
///
/// When the file exists or cannot be written.
pub fn level(root: &Path, name: &str) -> Result<(), String> {
    files::create(root, name, Level::begun().to_text().as_bytes())
}

/// Creates a mesh without a face.
///
/// # Errors
///
/// When the file exists or cannot be written.
pub fn mesh(root: &Path, name: &str) -> Result<(), String> {
    files::create(root, name, b"")
}

/// The line that keeps the level at `path` from being read, counting from 1, if there is one.
pub fn mistake_in_level(path: &Path) -> Option<usize> {
    let text = rivet_files::fs::read_to_string(path).ok()?;
    Level::parse(&text).err().map(|error| error.line)
}

/// The same for the mesh at `path`. Its editor shows faces that cannot be drawn.
pub fn mistake_in_mesh(path: &Path) -> Option<usize> {
    let text = rivet_files::fs::read_to_string(path).ok()?;
    Mesh::parse(&text).err().map(|error| error.line)
}

/// The same for the figure at `path`. What is wrong with its meshes is not in its text.
pub fn mistake_in_figure(path: &Path) -> Option<usize> {
    let text = std::fs::read_to_string(path).ok()?;
    Figure::parse(&text).err().map(|error| error.line)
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
        level(root, "a.level").unwrap();
        assert_eq!(mistake_in_level(&root.join("a.level")), None);
        std::fs::write(root.join("b.level"), "near 5\nput a 0 0 0\n").unwrap();
        assert_eq!(mistake_in_level(&root.join("b.level")), Some(2));
        mesh(root, "a.mesh").unwrap();
        assert_eq!(mistake_in_mesh(&root.join("a.mesh")), None);
        std::fs::write(root.join("b.mesh"), "point a 0 0 0\nface a b c\n").unwrap();
        assert_eq!(mistake_in_mesh(&root.join("b.mesh")), Some(2));
        assert!(picture(root, "b.png", 0, 8).is_err());
        assert!(map(root, "b.map", MAX_MAP_WIDTH as u32 + 1, 2, "").is_err());
    }
}
