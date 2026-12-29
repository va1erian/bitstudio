//! Loads the pictures and maps a program names.

use rivet_assets::{
    AssetError, Map, Packer, Picture, SpriteId, TileSet, TileSetId, letter_tails, letter_widths,
};
use rivet_mir::Kind;
use rivet_mir::assets::{Assets, LETTERS, MAX_LETTER_TILES};
use rivet_syntax::ast::{File, Name};
use rivet_syntax::{Site, Span};

use crate::context::{Checked, Context, Symbol};
use crate::declared::{self, Declared, Frames};
use crate::letter_use::LetterUse;
use crate::pictures::{self, Shown};
use crate::rows::{Listed, Row};
use crate::screens::Screens;
use crate::types::Type;
use crate::{Canvas, Files, Font, MANIFEST_FILE, Options, companies, maps, space};

/// Where problems of the manifest are.
pub const MANIFEST: Span = Span {
    file: MANIFEST_FILE,
    start: 0,
    end: 0,
};

/// A picture that waits for its place in video memory.
enum Pending<'a> {
    Tiles(Declared<'a>, TileSetId),
    Sprite(Declared<'a>, SpriteId, (u32, u32, u32)),
}

impl Pending<'_> {
    fn name(&self) -> &str {
        match self {
            Pending::Tiles(asset, _) | Pending::Sprite(asset, ..) => &asset.variable.name.text,
        }
    }
}

/// The pictures of a program.
#[derive(Default)]
struct Pictures<'a> {
    pending: Vec<Pending<'a>>,
    /// Names whose picture has a problem that was reported.
    broken: Vec<&'a str>,
    /// What the maps show of the tile sheets.
    screens: Screens,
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
    /// The pictures that fill the screen.
    pub shown: Shown,
    /// The width of each letter in pixels.
    pub widths: Vec<u8>,
    /// The column of its tile where each of them begins, in a 3D project: its letters are
    /// drawn from the tiles of the font.
    pub lefts: Vec<u8>,
    /// The picture with the tail of each letter, or 0.
    pub tails: Vec<u8>,
    /// The palette entry of each colour of the canvas.
    pub inks: Vec<u8>,
}

/// Loads every asset and declares its name. The tiles of the font are only in
/// video memory if the program puts its letters in cells, which `uses` says.
pub fn load<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    options: &Options,
    uses: LetterUse,
) -> Graphics {
    let mut packer = Packer::new(cx.target);
    let loaded = about(cx, "`[font]`", |cx| {
        font(cx, &options.font, files, &mut packer, uses)
    });
    let (font, widths, tails) = match loaded {
        Ok((id, own)) => (Some(id), letter_widths(&own), letter_tails(&own)),
        Err(_) => (None, vec![8; LETTERS], vec![0; LETTERS]),
    };
    let mut pictures = Pictures::default();
    let assets = || {
        trees
            .iter()
            .flat_map(|f| &f.items)
            .filter_map(declared::asset)
    };
    for asset in assets() {
        declare(cx, files, &mut packer, &mut pictures, asset);
    }
    if let Some(wanted) = &options.canvas {
        let _ = about(cx, "`[canvas]`", |cx| canvas(cx, wanted, &mut packer));
    }
    let count = stages(cx, assets(), &pictures, &mut packer);
    let shown = pictures::declare(cx, files, options, &mut packer, count, assets());
    let packed = match packer.finish() {
        Ok(mut packed) => {
            let census = &mut packed.assets.census;
            pictures.screens.count(cx.target, &packed.tile_sets, census);
            packed.assets.packed = options.pack_pictures && cx.target.is_console();
            packed
        }
        Err(error) => {
            // At what it is about, or the last declaration that takes video memory;
            // without one, it is the canvas of the manifest.
            let named = assets().find(|a| error.asset() == Some(&a.variable.name.text));
            let last = || assets().rfind(|a| a.constructor.text != "map");
            let span = named.or_else(last).map(|a| a.variable.name.span);
            let _ = cx.error::<()>(span.unwrap_or(MANIFEST), error.to_string());
            rivet_assets::Packed {
                assets: Assets::default(),
                tile_sets: Vec::new(),
                letter_cell: 0,
                letters_taken: vec![0],
                inks: Vec::new(),
            }
        }
    };
    let listed = Listed::of(trees);
    for asset in pictures.pending {
        match asset {
            Pending::Tiles(asset, id) => {
                let set = packed.tile_sets.get(id.0);
                let symbol = tiles_symbol(cx, set, &asset.variable.name, &listed);
                // Without a place, which was reported, its type is unknown.
                if let (Some(_), Symbol::Value(ty, _)) = (set, symbol) {
                    let _ = asset.typed(cx, ty);
                }
                cx.declare(&asset.variable.name, symbol);
            }
            Pending::Sprite(asset, id, shape) => {
                let index = usize::from(id.0);
                if cx.images.len() <= index {
                    cx.images.resize(index + 1, (0, 0, 0));
                }
                cx.images[index] = shape;
                let symbol = Symbol::number(Type::Image, i32::from(id.0));
                cx.declare(&asset.variable.name, symbol);
            }
        }
    }
    let font = font.and_then(|id| packed.tile_sets.get(id.0));
    let font = font.and_then(|set| set.cells.first()).copied();
    Graphics {
        font: font.unwrap_or(0),
        letters: packed.letter_cell,
        letters_taken: packed.letters_taken,
        shown,
        inks: packed.inks,
        assets: packed.assets,
        widths,
        lefts: vec![0; LETTERS],
        tails,
    }
}

/// What the name of a tile sheet means: its first cell, from which a program
/// may count, or where its cells begin in the table of cells. `listed` says which
/// of them are all there.
fn tiles_symbol(
    cx: &mut Context<'_>,
    set: Option<&TileSet>,
    name: &Name,
    listed: &Listed,
) -> Symbol {
    // Without a place in video memory, which was reported, nobody knows whether
    // the name is a cell or the place of a sheet's cells.
    let Some(set) = set else {
        return Symbol::Unknown;
    };
    let first = i32::from(set.cells.first().copied().unwrap_or(0));
    if set.consecutive && !listed.has(&name.text) {
        return Symbol::number(Type::Tile, first);
    }
    let pool = &mut cx.tables[cx.pools.cells.index()].data;
    let place = pool.len() as i32;
    pool.extend(set.cells.iter().map(|&cell| i32::from(cell)));
    cx.filled(cx.pools.cells, name.span);
    if set.consecutive {
        cx.rows.insert(name.text.clone(), Row { first, place });
        return Symbol::number(Type::Tile, first);
    }
    Symbol::number(Type::Sheet, place)
}

/// Loads the file of one declaration. A name must exist even when its file has
/// a problem. Stages wait until all their pictures are there.
fn declare<'a>(
    cx: &mut Context<'a>,
    files: &dyn Files,
    packer: &mut Packer,
    pictures: &mut Pictures<'a>,
    asset: Declared<'a>,
) {
    let name = &asset.variable.name;
    match asset.constructor.text.as_str() {
        "tiles" => match asset.file(cx).and_then(|path| {
            let id = tiles(cx, files, packer, name, &path)?;
            Ok((id, path))
        }) {
            Ok((id, path)) => {
                pictures.screens.sheet(&path.text, id.0);
                pictures.pending.push(Pending::Tiles(asset, id));
            }
            Err(_) => {
                pictures.broken.push(&name.text);
                cx.declare(name, Symbol::Unknown);
            }
        },
        "image" => {
            let _ = asset.typed(cx, Type::Image);
            let loaded = asset
                .image(cx)
                .and_then(|frames| sprite(cx, files, packer, name, &frames));
            match loaded {
                Ok((id, shape)) => pictures.pending.push(Pending::Sprite(asset, id, shape)),
                Err(_) => {
                    pictures.broken.push(&name.text);
                    cx.images.push((0, 0, 0));
                    let id = (cx.images.len() - 1) as i32;
                    cx.declare(name, Symbol::number(Type::Image, id));
                }
            }
        }
        "map" => {
            let _ = asset.typed(cx, Type::Map);
            let at = asset.file(cx).and_then(|path| {
                let map = read_map(cx, files, &path)?;
                let at = map_tables(cx, name, &map);
                pictures.screens.map(map);
                Ok(at)
            });
            cx.declare(name, Symbol::number(Type::Map, at.unwrap_or(0)));
        }
        word @ ("mesh" | "texture" | "figure" | "level") => {
            let message = space::missing(Kind::Flat, "", word).unwrap_or_default();
            let _ = cx.error::<()>(asset.constructor.span, message);
            let ty = match word {
                "mesh" => Type::Mesh,
                "texture" => Type::Texture,
                "figure" => Type::Figure,
                _ => Type::Level,
            };
            cx.declare(name, Symbol::number(ty, 0));
        }
        _ => {}
    }
}

/// Declares the stages, in the order they are written, and tells the packer
/// what is in them. Returns how many there are.
fn stages<'a>(
    cx: &mut Context<'a>,
    assets: impl Iterator<Item = Declared<'a>>,
    pictures: &Pictures<'a>,
    packer: &mut Packer,
) -> usize {
    let stages: Vec<_> = assets
        .filter(|asset| asset.constructor.text == "stage")
        .collect();
    let companies = companies::of(cx, &stages);
    let mut own = Vec::new();
    for company in &companies {
        let (mut tiles, mut sprites) = (Vec::new(), Vec::new());
        for member in &company.own {
            match pictures.pending.iter().find(|p| p.name() == member.text) {
                Some(Pending::Tiles(_, id)) => tiles.push(*id),
                Some(Pending::Sprite(_, id, _)) => sprites.push(*id),
                None if pictures.broken.contains(&member.text.as_str()) => {}
                None => {
                    let _ = cx.not_for_stage(member, "`image`, `tiles` or `stage`");
                }
            }
        }
        own.push((tiles, sprites));
    }
    for (number, (asset, company)) in stages.iter().zip(&companies).enumerate() {
        let own = || company.stages.iter().map(|stage| &own[*stage]);
        let tiles: Vec<_> = own().flat_map(|(tiles, _)| tiles).copied().collect();
        let sprites: Vec<_> = own().flat_map(|(_, sprites)| sprites).copied().collect();
        let name = &asset.variable.name;
        let added = packer.stage(&name.text, &tiles, &sprites);
        let _ = asset_result(cx, name.span, added);
        let _ = asset.typed(cx, Type::Stage);
        cx.declare(name, Symbol::number(Type::Stage, number as i32));
    }
    stages.len()
}

/// What `load` reports is about `key` of the manifest.
pub fn about<'a, T>(
    cx: &mut Context<'a>,
    key: &str,
    load: impl FnOnce(&mut Context<'a>) -> Checked<T>,
) -> Checked<T> {
    let known = cx.problems.len();
    let result = load(cx);
    for problem in &mut cx.problems[known..] {
        problem.at = Site::Source(MANIFEST);
        problem.message = format!("{key}: {}", problem.message);
    }
    result
}

/// Adds the font, and returns its sheet and its picture.
fn font(
    cx: &mut Context<'_>,
    wanted: &Font,
    files: &dyn Files,
    packer: &mut Packer,
    uses: LetterUse,
) -> Checked<(TileSetId, Picture)> {
    let picture = font_picture(cx, wanted, files)?;
    let added = packer.tiles("the font", &picture);
    let id = asset_result(cx, MANIFEST, added)?;
    packer.font(id);
    if let Some(tiles) = wanted.letters {
        cx.letter_tiles = letter_tiles(cx, MANIFEST, tiles)?;
        let added = packer.letters(id, &picture, cx.letter_tiles, uses.cells, !uses.back);
        asset_result(cx, MANIFEST, added)?;
    }
    Ok((id, picture))
}

/// The picture of the font, which has all letters.
pub fn font_picture(cx: &mut Context<'_>, wanted: &Font, files: &dyn Files) -> Checked<Picture> {
    let picture = match &wanted.file {
        Some(file) => {
            let path = Name {
                text: file.clone(),
                span: MANIFEST,
            };
            picture(cx, files, &path)?
        }
        None => rivet_assets::font(),
    };
    let tiles = (picture.width / 8 * (picture.height / 8)) as usize;
    if tiles < LETTERS {
        let message = format!("a font has {LETTERS} tiles, from the space on; this has {tiles}");
        return cx.error(MANIFEST, message);
    }
    Ok(picture)
}

fn canvas(cx: &mut Context<'_>, wanted: &Canvas, packer: &mut Packer) -> Checked<()> {
    let target = cx.target;
    let colors: Vec<u16> = wanted.inks.iter().map(|ink| target.color(ink.0)).collect();
    let added = packer.canvas(wanted.width, wanted.height, &colors);
    asset_result(cx, MANIFEST, added)?;
    // The packer refused what would not fit.
    cx.canvas = Some((wanted.width as u16, wanted.height as u16));
    Ok(())
}

fn letter_tiles(cx: &mut Context<'_>, span: Span, tiles: u32) -> Checked<u16> {
    let most = u32::from(MAX_LETTER_TILES);
    if !(1..=most).contains(&tiles) {
        return cx.error(span, format!("letters take between 1 and {most} tiles"));
    }
    Ok(tiles as u16)
}

pub fn asset_result<T>(
    cx: &mut Context<'_>,
    at: Span,
    result: Result<T, AssetError>,
) -> Checked<T> {
    result.or_else(|error| cx.error(at, error.to_string()))
}

pub fn read(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Vec<u8>> {
    files
        .read(&path.text)
        .or_else(|reason| cx.error(path.span, format!("cannot read `{}`: {reason}", path.text)))
}

pub fn picture(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Picture> {
    let bytes = read(cx, files, path)?;
    picture_result(cx, files, path, Picture::decode_png(&bytes))
}

/// The same for what is wrong with a picture, which may be the one of this machine.
fn picture_result<T>(
    cx: &mut Context<'_>,
    files: &dyn Files,
    path: &Name,
    result: Result<T, AssetError>,
) -> Checked<T> {
    result.or_else(|error| {
        let version = files.version(&path.text);
        let here = version.map_or(String::new(), |file| format!("{file}: "));
        cx.error(path.span, format!("{here}{error}"))
    })
}

fn tiles(
    cx: &mut Context<'_>,
    files: &dyn Files,
    packer: &mut Packer,
    name: &Name,
    path: &Name,
) -> Checked<TileSetId> {
    let picture = picture(cx, files, path)?;
    picture_result(cx, files, path, packer.tiles(&name.text, &picture))
}

fn sprite(
    cx: &mut Context<'_>,
    files: &dyn Files,
    packer: &mut Packer,
    name: &Name,
    frames: &Frames,
) -> Checked<(SpriteId, (u32, u32, u32))> {
    let (path, (width, height)) = (&frames.path, frames.size);
    let picture = picture(cx, files, path)?;
    let added = packer.sprite(&name.text, &picture, width, height);
    let id = picture_result(cx, files, path, added)?;
    if let Some(shown) = frames.shown {
        let streamed = packer.stream(id, shown);
        picture_result(cx, files, path, streamed)?;
    }
    let frames = (picture.width / width) * (picture.height / height);
    Ok((id, (width, height, frames)))
}

fn read_map(cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Map> {
    let bytes = read(cx, files, path)?;
    let text = String::from_utf8_lossy(&bytes);
    asset_result(cx, path.span, Map::parse(&text))
}

/// Adds a map to the tables of maps, places and blocks, and returns where; see
/// `maps.rs`.
fn map_tables(cx: &mut Context<'_>, name: &Name, map: &Map) -> i32 {
    let tables = [cx.pools.maps, cx.pools.spill.places[0], cx.pools.blocks];
    let [headers, places, blocks] = tables.map(|table| table.index());
    let mut used = std::mem::take(&mut cx.tables[places].data);
    let mut known = std::mem::take(&mut cx.tables[blocks].data);
    let at = maps::pack(map, &mut cx.tables[headers].data, &mut used, &mut known);
    cx.tables[places].data = used;
    cx.tables[blocks].data = known;
    for table in tables {
        cx.filled(table, name.span);
    }
    at as i32
}
