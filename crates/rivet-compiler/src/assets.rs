//! Loads the pictures and maps a program names.

use rivet_assets::{
    AssetError, Map, Packer, Picture, SpriteId, TileSet, TileSetId, letter_tails, letter_widths,
};
use rivet_mir::assets::{Assets, LETTERS, MAX_LETTER_TILES};
use rivet_syntax::Span;
use rivet_syntax::ast::{Canvas, File, Font, Item, Name};

use crate::Files;
use crate::context::{Checked, Context, Symbol};
use crate::types::Type;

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

/// The graphics of a program, and what the prelude has to know about them.
pub struct Graphics {
    /// What the machine loads.
    pub assets: Assets,
    /// The cell of the font's first tile.
    pub font: u16,
    /// The cell of the first tile letters are drawn into.
    pub letters: u16,
    /// For each stage, how many of the tiles for letters it uses itself.
    pub letters_taken: Vec<u16>,
    /// The width of each letter in pixels.
    pub widths: Vec<u8>,
    /// The picture with the tail of each letter, or 0.
    pub tails: Vec<u8>,
    /// The palette entry of each colour of the canvas.
    pub inks: Vec<u8>,
}

/// Loads every asset and declares its name. The tiles of the font are only in
/// video memory if the program `counts_letters`: puts them in cells.
pub fn load<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    counts_letters: bool,
) -> Graphics {
    let mut packer = Packer::new(cx.target);
    let (font, widths, tails) = match font(cx, trees, files, &mut packer, counts_letters) {
        Ok((id, own)) => (Some(id), letter_widths(&own), letter_tails(&own)),
        Err(_) => (None, vec![8; LETTERS], vec![0; LETTERS]),
    };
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
    let _ = canvas(cx, trees, &mut packer);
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
                letter_cell: 0,
                letters_taken: vec![0],
                inks: Vec::new(),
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
    Graphics {
        font: font.unwrap_or(0),
        letters: packed.letter_cell,
        letters_taken: packed.letters_taken,
        inks: packed.inks,
        assets: packed.assets,
        widths,
        tails,
    }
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
        let _ = asset_result(cx, name.span, added);
        cx.declare(name, Symbol::Value(Type::Stage, number as i32));
    }
}

/// Adds the font, and returns its sheet and its picture.
fn font<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    packer: &mut Packer,
    counts_letters: bool,
) -> Checked<(TileSetId, Picture)> {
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
        let added = packer.letters(id, &picture, cx.letter_tiles, counts_letters);
        asset_result(cx, *span, added)?;
    }
    Ok((id, picture))
}

/// Adds the canvas, if there is one.
fn canvas<'a>(cx: &mut Context<'a>, trees: &'a [File], packer: &mut Packer) -> Checked<()> {
    let mut canvases = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| match item {
            Item::Canvas(canvas) => Some(canvas),
            _ => None,
        });
    let Some(Canvas { span, size, inks }) = canvases.next() else {
        return Ok(());
    };
    if let Some(second) = canvases.next() {
        return cx.error(second.span, "a program has one canvas");
    }
    let colors: Checked<Vec<u16>> = inks
        .iter()
        .map(|ink| cx.eval(ink, Type::Color).map(|color| color as u16))
        .collect();
    let added = packer.canvas(size.0, size.1, &colors?);
    asset_result(cx, *span, added)?;
    cx.canvas = Some((size.0 as u16, size.1 as u16));
    Ok(())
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
