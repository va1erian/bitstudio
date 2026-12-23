//! Loads the pictures and maps a program names.

use rivet_assets::{AssetError, Map, Packer, Picture, SpriteId, TileSetId, letter_widths};
use rivet_mir::assets::{Assets, LETTERS, MAX_LETTER_TILES};
use rivet_syntax::Span;
use rivet_syntax::ast::{File, Font, Item, Name};

use crate::Files;
use crate::context::{Checked, Context, Symbol};
use crate::types::Type;

/// A picture that waits for its place in video memory.
enum Pending<'a> {
    Tiles(&'a Name, TileSetId),
    Sprite(&'a Name, SpriteId, (u32, u32, u32)),
}

/// The graphics of a program, and what the prelude has to know about them.
pub struct Graphics {
    /// What the machine loads.
    pub assets: Assets,
    /// The cell of the font's first tile.
    pub font: u16,
    /// The cell of the first tile letters are drawn into.
    pub letters: u16,
    /// The width of each letter in pixels.
    pub widths: Vec<u8>,
}

/// Loads every asset and declares its name.
pub fn load<'a>(cx: &mut Context<'a>, trees: &'a [File], files: &dyn Files) -> Graphics {
    let mut packer = Packer::new(cx.target);
    let (font, widths) = match font(cx, trees, files, &mut packer) {
        Ok((id, widths)) => (Some(id), widths),
        Err(_) => (None, vec![8; LETTERS]),
    };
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
                letter_cell: 0,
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
    Graphics {
        font: font.map_or(0, |id| first_cell(&id)),
        letters: packed.letter_cell,
        assets: packed.assets,
        widths,
    }
}

/// Adds the font, and returns its sheet and the widths of its letters.
fn font<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    packer: &mut Packer,
) -> Checked<(TileSetId, Vec<u8>)> {
    let mut fonts = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| match item {
            Item::Font(font) => Some(font),
            _ => None,
        });
    let own = fonts.next();
    if let Some(second) = fonts.next() {
        let _ = cx.error::<()>(second.span, "a program has one font");
    }
    let path = own.and_then(|font| font.path.as_ref());
    let picture = match path {
        Some(path) => picture(cx, files, path)?,
        None => rivet_assets::font(),
    };
    let span = path.map(|path| path.span).unwrap_or_default();
    let tiles = (picture.width / 8 * (picture.height / 8)) as usize;
    if tiles < LETTERS {
        let message = format!("a font has {LETTERS} tiles, from the space on; this has {tiles}");
        return cx.error(span, message);
    }
    let added = packer.tiles("the font", &picture);
    let id = asset_result(cx, span, added)?;
    if let Some(Font {
        span,
        tiles: Some(tiles),
        ..
    }) = own
    {
        cx.letter_tiles = letter_tiles(cx, *span, *tiles)?;
        packer.letters(id, &picture, cx.letter_tiles);
    }
    Ok((id, letter_widths(&picture)))
}

fn letter_tiles(cx: &mut Context<'_>, span: Span, tiles: u32) -> Checked<u16> {
    let most = u32::from(MAX_LETTER_TILES);
    if !(1..=most).contains(&tiles) {
        return cx.error(span, format!("letters take between 1 and {most} tiles"));
    }
    Ok(tiles as u16)
}

fn asset_result<T>(cx: &mut Context<'_>, at: Span, result: Result<T, AssetError>) -> Checked<T> {
    result.or_else(|error| cx.error(at, error.to_string()))
}

fn read(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Vec<u8>> {
    files
        .read(&path.text)
        .or_else(|reason| cx.error(path.span, format!("cannot read `{}`: {reason}", path.text)))
}

fn picture(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Picture> {
    let bytes = read(cx, files, path)?;
    asset_result(cx, path.span, Picture::decode_png(&bytes))
}

fn tiles(
    cx: &mut Context<'_>,
    files: &dyn Files,
    packer: &mut Packer,
    name: &Name,
    path: &Name,
) -> Checked<TileSetId> {
    let picture = picture(cx, files, path)?;
    asset_result(cx, path.span, packer.tiles(&name.text, &picture))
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
    let id = asset_result(
        cx,
        path.span,
        packer.sprite(&name.text, &picture, width, height),
    )?;
    let frames = (picture.width / width) * (picture.height / height);
    Ok((id, (width, height, frames)))
}

/// Adds a map to the maps table as `[width, height, cell...]`.
fn map(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<i32> {
    let bytes = read(cx, files, path)?;
    let text = String::from_utf8_lossy(&bytes);
    let map = asset_result(cx, path.span, Map::parse(&text))?;
    let pool = &mut cx.tables[cx.pools.maps.index()].data;
    let at = pool.len();
    pool.extend([i32::from(map.width), i32::from(map.height)]);
    pool.extend(map.cells.iter().map(|cell| i32::from(*cell)));
    Ok(at as i32)
}
