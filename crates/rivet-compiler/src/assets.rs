//! Loads the pictures and maps a program names.

use rivet_assets::{AssetError, Map, Packer, Picture, SpriteId, TileSet, TileSetId};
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

/// The pictures of a program by the names of their `tiles` and `sprite`.
#[derive(Default)]
struct Pictures<'a> {
    pending: Vec<Pending<'a>>,
    /// Names whose picture has a problem that was reported.
    broken: Vec<&'a str>,
}

/// Loads every asset, declares its name and returns the graphics and the
/// cell of the font's first tile.
pub fn load<'a>(cx: &mut Context<'a>, trees: &'a [File], files: &dyn Files) -> (Assets, u16) {
    let mut packer = Packer::new(cx.target);
    let font = font(cx, trees, files, &mut packer);
    let mut pictures = Pictures::default();
    for item in trees.iter().flat_map(|f| &f.items) {
        // A name must exist even when its file has a problem.
        match item {
            Item::Tiles(name, path) => match tiles(cx, files, &mut packer, name, path) {
                Ok(id) => pictures.pending.push(Pending::Tiles(name, id)),
                Err(_) => {
                    pictures.broken.push(&name.text);
                    cx.declare(name, Symbol::Value(Type::Tile, 0));
                }
            },
            Item::Sprite(name, size, path) => {
                match sprite(cx, files, &mut packer, name, *size, path) {
                    Ok((id, shape)) => {
                        pictures.pending.push(Pending::Sprite(name, id, shape));
                    }
                    Err(_) => {
                        pictures.broken.push(&name.text);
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
    stages(cx, trees, &pictures, &mut packer);
    let packed = match packer.finish() {
        Ok(packed) => packed,
        Err(error) => {
            let span = trees
                .iter()
                .rev()
                .flat_map(|f| &f.items)
                .find_map(|item| match item {
                    Item::Tiles(name, _) | Item::Sprite(name, ..) | Item::Stage(name, _) => {
                        Some(name.span)
                    }
                    _ => None,
                });
            let _ = cx.error::<()>(span.unwrap_or_default(), error.to_string());
            rivet_assets::Packed {
                assets: Assets::default(),
                tile_sets: Vec::new(),
            }
        }
    };
    for asset in pictures.pending {
        match asset {
            Pending::Tiles(name, id) => {
                let symbol = tiles_symbol(cx, packed.tile_sets.get(id.0));
                cx.declare(name, symbol);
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
    let font = font.and_then(|id| packed.tile_sets.get(id.0));
    let font = font.and_then(|set| set.cells.first()).copied();
    (packed.assets, font.unwrap_or(0))
}

/// What the name of a tile sheet means: its first cell, from which a program
/// may count, or where its cells begin in the table of cells.
fn tiles_symbol(cx: &mut Context<'_>, set: Option<&TileSet>) -> Symbol {
    let Some(set) = set else {
        return Symbol::Value(Type::Tile, 0);
    };
    if set.consecutive {
        let first = set.cells.first().copied().unwrap_or(0);
        return Symbol::Value(Type::Tile, first.into());
    }
    let pool = &mut cx.tables[cx.pools.cells.index()].data;
    let at = pool.len() as i32;
    pool.extend(set.cells.iter().map(|&cell| i32::from(cell)));
    Symbol::Value(Type::Sheet, at)
}

/// Declares the stages and tells the packer what is in them.
fn stages<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    pictures: &Pictures<'a>,
    packer: &mut Packer,
) {
    let items = trees.iter().flat_map(|f| &f.items);
    let stages = items.filter_map(|item| match item {
        Item::Stage(name, members) => Some((name, members)),
        _ => None,
    });
    for (number, (name, members)) in stages.enumerate() {
        let (mut tiles, mut sprites) = (Vec::new(), Vec::new());
        for member in members {
            let found = pictures.pending.iter().find(|p| match p {
                Pending::Tiles(name, _) | Pending::Sprite(name, ..) => name.text == member.text,
            });
            match found {
                Some(Pending::Tiles(_, id)) => tiles.push(*id),
                Some(Pending::Sprite(_, id, _)) => sprites.push(*id),
                None if pictures.broken.contains(&member.text.as_str()) => {}
                None => {
                    let message = format!("there are no `tiles` or `sprite` `{}`", member.text);
                    let _ = cx.error::<()>(member.span, message);
                }
            }
        }
        let added = packer.stage(&name.text, &tiles, &sprites);
        let _ = asset_result(cx, name, added);
        cx.declare(name, Symbol::Value(Type::Stage, number as i32));
    }
}

/// Adds the program's font, or the built-in one.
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
