//! A map file and the tile set it names.

use std::path::{Path, PathBuf};

use rivet_assets::{Map, Picture};

use crate::EditorError;
use crate::map::TileSet;
use crate::project::pictures;

/// A `.map` file read for editing.
#[derive(Debug)]
pub struct MapFile {
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) map: Map,
    /// The file as it was read, to notice when another program writes it.
    pub(super) disk: Vec<u8>,
    /// The project's pictures, for the tile set list.
    pub(super) pictures: Vec<String>,
}

impl MapFile {
    /// Reads the map at `path` in the project at `project_root`. A missing or
    /// broken tile set is not an error: the editor says so and lets another be
    /// chosen.
    pub fn load(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
    ) -> Result<MapFile, EditorError> {
        let (root, path) = (project_root.into(), path.into());
        let (disk, map) = read(&path)?;
        let mut found = pictures(&root);
        if let Some(named) = &map.tiles
            && !found.contains(named)
        {
            found.push(named.clone());
            found.sort();
        }
        Ok(MapFile {
            root,
            path,
            map,
            disk,
            pictures: found,
        })
    }
}

/// Reads the map at `path`, with the bytes it was read from.
pub(super) fn read(path: &Path) -> Result<(Vec<u8>, Map), EditorError> {
    let bytes = rivet_files::fs::read(path).map_err(|error| EditorError::file(path, error))?;
    let text = std::str::from_utf8(&bytes).map_err(|error| EditorError::file(path, error))?;
    let map = Map::parse(text).map_err(|error| EditorError::file(path, error))?;
    Ok((bytes, map))
}

/// Reads the tile set `relative` names in the project at `root`, in
/// squares of `side` pixels.
pub(super) fn load_tiles(root: &Path, relative: &str, side: u16) -> Result<TileSet, String> {
    let bytes = rivet_files::fs::read(root.join(relative))
        .map_err(|error| format!("Cannot read {relative}: {error}"))?;
    let picture = Picture::decode_png(&bytes).map_err(|error| format!("{relative}: {error}"))?;
    TileSet::new(picture, side)
        .ok_or_else(|| format!("{relative} is smaller than one {side}x{side} tile"))
}
