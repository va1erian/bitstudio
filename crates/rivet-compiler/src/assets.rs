//! Loads the pictures and maps a program names.

use rivet_assets::{AssetError, Map, Packer, Picture, SpriteId, TileSetId};
use rivet_mir::assets::Assets;
use rivet_syntax::ast::{File, Item, Name};

use crate::Files;
use crate::context::{Checked, Context, Symbol};
use crate::types::Type;

/// Tiles of a font: ASCII from the space on.
const FONT_TILES: usize = 96;

/// A picture that waits for its place in video memory.
enum Pending<'a> {
    Tiles(&'a Name, TileSetId),
    Sprite(&'a Name, SpriteId, (u32, u32, u32)),
}

/// Loads every asset, declares its name and returns the graphics and the
/// cell of the font's first tile.
pub fn load<'a>(cx: &mut Context<'a>, trees: &'a [File], files: &dyn Files) -> (Assets, u16) {
    let mut packer = Packer::new(cx.target);
    let font = font(cx, trees, files, &mut packer);
    let mut pending = Vec::new();
    for item in trees.iter().flat_map(|f| &f.items) {
        // A name must exist even when its file has a problem.
        match item {
            Item::Tiles(name, path) => match tiles(cx, files, &mut packer, name, path) {
                Ok(id) => pending.push(Pending::Tiles(name, id)),
                Err(_) => cx.declare(name, Symbol::Value(Type::Tile, 0)),
            },
            Item::Sprite(name, size, path) => {
                match sprite(cx, files, &mut packer, name, *size, path) {
                    Ok((id, shape)) => pending.push(Pending::Sprite(name, id, shape)),
                    Err(_) => {
                        cx.images.push((size.0, size.1, 1));
                        let id = (cx.images.len() - 1) as i32;
                        cx.declare(name, Symbol::Value(Type::Image, id));
                    }
                }
            }
            Item::Map(name, path) => {
                let at = map(cx, files, path).unwrap_or(0);
                cx.declare(name, Symbol::Value(Type::Map, at));
            }
            _ => {}
        }
    }
    let packed = match packer.finish() {
        Ok(packed) => packed,
        Err(error) => {
            let span = trees
                .iter()
                .rev()
                .flat_map(|f| &f.items)
                .find_map(|item| match item {
                    Item::Tiles(name, _) | Item::Sprite(name, ..) => Some(name.span),
                    _ => None,
                });
            let _ = cx.error::<()>(span.unwrap_or_default(), error.to_string());
            rivet_assets::Packed {
                assets: Assets::default(),
                tile_sets: Vec::new(),
            }
        }
    };
    let first_cell = |id: &TileSetId| {
        packed
            .tile_sets
            .get(id.0)
            .and_then(|set| set.cells.first())
            .copied()
            .unwrap_or(0)
    };
    for asset in pending {
        match asset {
            Pending::Tiles(name, id) => {
                let cell = i32::from(first_cell(&id));
                cx.declare(name, Symbol::Value(Type::Tile, cell));
            }
            Pending::Sprite(name, id, shape) => {
                let index = usize::from(id.0);
                if cx.images.len() <= index {
                    cx.images.resize(index + 1, (0, 0, 0));
                }
                cx.images[index] = shape;
                cx.declare(name, Symbol::Value(Type::Image, i32::from(id.0)));
            }
        }
    }
    (packed.assets, font.map_or(0, |id| first_cell(&id)))
}

fn font<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    packer: &mut Packer,
) -> Option<TileSetId> {
    let mut paths = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| match item {
            Item::Font(path) => Some(path),
            _ => None,
        });
    let own = paths.next();
    if let Some(second) = paths.next() {
        let _ = cx.error::<()>(second.span, "a program has one font");
    }
    let picture = match own {
        Some(path) => picture(cx, files, path).ok()?,
        None => rivet_assets::font(),
    };
    let tiles = (picture.width / 8 * (picture.height / 8)) as usize;
    let span = own.map(|path| path.span).unwrap_or_default();
    if tiles < FONT_TILES {
        let message = format!("a font has {FONT_TILES} tiles, from the space on; this has {tiles}");
        let _ = cx.error::<()>(span, message);
        return None;
    }
    let added = packer.tiles("the font", &picture);
    asset_result(
        cx,
        own.unwrap_or(&Name {
            text: String::new(),
            span,
        }),
        added,
    )
    .ok()
}

fn asset_result<T>(cx: &mut Context<'_>, at: &Name, result: Result<T, AssetError>) -> Checked<T> {
    result.or_else(|error| cx.error(at.span, error.to_string()))
}

fn read(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Vec<u8>> {
    files
        .read(&path.text)
        .or_else(|reason| cx.error(path.span, format!("cannot read `{}`: {reason}", path.text)))
}

fn picture(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Picture> {
    let bytes = read(cx, files, path)?;
    asset_result(cx, path, Picture::decode_png(&bytes))
}

fn tiles(
    cx: &mut Context<'_>,
    files: &dyn Files,
    packer: &mut Packer,
    name: &Name,
    path: &Name,
) -> Checked<TileSetId> {
    let picture = picture(cx, files, path)?;
    asset_result(cx, path, packer.tiles(&name.text, &picture))
}

fn sprite(
    cx: &mut Context<'_>,
    files: &dyn Files,
    packer: &mut Packer,
    name: &Name,
    (width, height): (u32, u32),
    path: &Name,
) -> Checked<(SpriteId, (u32, u32, u32))> {
    let picture = picture(cx, files, path)?;
    let id = asset_result(cx, path, packer.sprite(&name.text, &picture, width, height))?;
    let frames = (picture.width / width) * (picture.height / height);
    Ok((id, (width, height, frames)))
}

/// Adds a map to the maps table as `[width, height, cell...]`.
fn map(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<i32> {
    let bytes = read(cx, files, path)?;
    let text = String::from_utf8_lossy(&bytes);
    let map = asset_result(cx, path, Map::parse(&text))?;
    let pool = &mut cx.tables[cx.pools.maps.index()].data;
    let at = pool.len();
    pool.extend([i32::from(map.width), i32::from(map.height)]);
    pool.extend(map.cells.iter().map(|cell| i32::from(*cell)));
    Ok(at as i32)
}
