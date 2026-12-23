//! A map file and the tile set it names.

use std::path::{Path, PathBuf};

use rivet_assets::{Map, Picture};

use crate::EditorError;
use crate::map::TileSet;
use crate::project::{pictures, write_atomic};

/// A `.map` file read for editing.
#[derive(Debug)]
pub struct MapFile {
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) map: Map,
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
        let text =
            std::fs::read_to_string(&path).map_err(|error| EditorError::file(&path, error))?;
        let map = Map::parse(&text).map_err(|error| EditorError::file(&path, error))?;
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
            pictures: found,
        })
    }

    /// The file's name, for titles.
    pub(super) fn name(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

/// Reads the tile set `relative` names in the project at `root`.
pub(super) fn load_tiles(root: &Path, relative: &str) -> Result<TileSet, String> {
    let bytes = std::fs::read(root.join(relative))
        .map_err(|error| format!("Cannot read {relative}: {error}"))?;
    let picture = Picture::decode_png(&bytes).map_err(|error| format!("{relative}: {error}"))?;
    TileSet::new(picture).ok_or_else(|| format!("{relative} is smaller than one 8x8 tile"))
}

/// Writes `map` to `path`, replacing it only if the whole text was written.
pub(super) fn save(path: &Path, map: &Map) -> Result<(), EditorError> {
    write_atomic(path, map.to_text().as_bytes())
}
