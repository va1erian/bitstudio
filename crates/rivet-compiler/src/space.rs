//! What a 3D project has instead of the graphics of a 2D one, and what neither
//! has of the other.

use rivet_mir::Kind;
use rivet_mir::assets::{Assets, LETTERS};
use rivet_mir::space::{Face, Mesh, Space, UNIT};
use rivet_syntax::ast::{File, SoundFile, SoundItem};

use crate::assets::{self, Graphics, MANIFEST};
use crate::context::{Checked, Context, Symbol};
use crate::declared::{self, Declared};
use crate::figures::Figures;
use crate::levels::Levels;
use crate::meshes::Meshes;
use crate::types::Type;
use crate::{Files, Options, builtins};

/// That a project of a kind has no `owner.word`, or `word` alone if `owner` is empty,
/// if only the other kind does.
pub fn missing(kind: Kind, owner: &str, word: &str) -> Option<String> {
    let place = builtins::kind_of(owner, word)?;
    let dot = if owner.is_empty() { "" } else { "." };
    (place != kind).then(|| format!("a {} project has no `{owner}{dot}{word}`", kind.title()))
}

/// Loads the font, the meshes and the levels. The assets of a 2D project are reported.
pub fn load<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    files: &dyn Files,
    options: &Options,
) -> Graphics {
    let items = trees.iter().flat_map(|f| &f.items);
    let mut meshes = Meshes::default();
    let mut figures = Figures::new();
    let mut levels = Levels::new();
    for asset in items.filter_map(declared::asset) {
        match asset.constructor.text.as_str() {
            "mesh" => meshes.declare(cx, files, asset),
            "texture" => meshes.declare_boards(cx, files, asset),
            "figure" => figures.declare(cx, files, asset, &mut meshes),
            "level" => levels.declare(cx, files, asset, &mut meshes),
            _ => refuse(cx, asset),
        }
    }
    constants(cx, &meshes);
    figures.finish(cx);
    levels.finish(cx, meshes.shapes.meshes.len());
    if options.canvas.is_some() {
        let _ = cx.error::<()>(MANIFEST, "a 3D project has no `[canvas]`");
    }
    if options.font.letters.is_some() {
        let _ = cx.error::<()>(MANIFEST, "`[font]`: a 3D project has no `letters`");
    }
    let glyphs = assets::about(cx, "`[font]`", |cx| {
        let picture = assets::font_picture(cx, &options.font, files)?;
        assets::asset_result(cx, MANIFEST, rivet_assets::glyphs(&picture, cx.target))
    });
    Graphics {
        assets: Assets {
            space: Space {
                glyphs: glyphs.unwrap_or_default(),
                textures: meshes.shapes.textures,
                meshes: meshes.shapes.meshes,
                blanks: options.blanks(),
            },
            ..Assets::default()
        },
        font: 0,
        letters: 0,
        letters_taken: vec![0],
        widths: vec![8; LETTERS],
        tails: vec![0; LETTERS],
        inks: Vec::new(),
    }
}

/// Tells the prelude how far each mesh reaches from its middle, how many frames a board has
/// that begins with it, and which part of which texture a board shows. Programs without
/// meshes have one that is not there.
fn constants(cx: &mut Context<'_>, meshes: &Meshes) {
    let or_none = |mut numbers: Vec<i32>, none: i32| {
        if numbers.is_empty() {
            numbers.push(none);
        }
        numbers
    };
    let reaches = or_none(meshes.shapes.meshes.iter().map(reach).collect(), -1);
    let frames = or_none(meshes.frames.iter().map(|n| i32::from(*n)).collect(), 0);
    let pictures = or_none(meshes.shapes.meshes.iter().flat_map(picture).collect(), 0);
    let mut declare = |name: &'static str, ty: Type, data: Vec<i32>| {
        let len = data.len() as u16;
        let table = cx.table(name.into(), ty.mir(), data);
        let entry = (Symbol::table(ty, table, len), crate::PRELUDE_FILE);
        cx.symbols.insert(name, entry);
    };
    declare("__REACHES", Type::Fix, reaches);
    declare("__FRAMES", Type::U16, frames);
    declare("__PICTURES", Type::U16, pictures);
}

/// The texture that is on a board, the corner of the part that it shows, and its width and
/// height. Nobody asks for that of another mesh.
fn picture(board: &Mesh) -> [i32; 5] {
    let face = board.faces.first();
    let shown = |face: &Face| {
        let [first, _, last, ..] = face.corners.as_slice() else {
            return None;
        };
        // A corner is on the last pixel that is seen.
        let side = |axis: usize| i32::from(last.place[axis]) - i32::from(first.place[axis]) + 1;
        let [left, top] = first.place.map(i32::from);
        Some([face.texture?.into(), left, top, side(0), side(1)])
    };
    face.and_then(shown).unwrap_or_default()
}

/// The distance of the point that is farthest from the middle, as a `fix`.
pub fn reach(mesh: &Mesh) -> i32 {
    let square = |point: &[i16; 3]| point.map(|n| f64::from(n) * f64::from(n)).iter().sum();
    let most = mesh.points.iter().map(square).fold(0.0, f64::max);
    (most.sqrt() * f64::from(0x1_0000 / UNIT)).ceil() as i32
}

/// Reports an asset of a 2D project. Its name exists, so that what uses it is not
/// reported too.
fn refuse<'a>(cx: &mut Context<'a>, asset: Declared<'a>) {
    let word = &asset.constructor.text;
    let message = missing(Kind::Space, "", word).unwrap_or_default();
    let _ = cx.error::<()>(asset.constructor.span, message);
    let ty = match word.as_str() {
        "image" => {
            cx.images.resize(1, (0, 0, 0));
            Type::Image
        }
        "map" => Type::Map,
        "stage" => Type::Stage,
        _ => Type::Tile,
    };
    cx.declare(&asset.variable.name, Symbol::number(ty, 0));
}

/// Reports the sounds of a program, as nothing plays them yet.
pub fn no_sounds(cx: &mut Context<'_>, files: &[SoundFile]) {
    let first = files.iter().filter_map(|file| file.items.first());
    for item in first {
        let (SoundItem::Sound(group) | SoundItem::Music(group) | SoundItem::Instrument(group)) =
            item;
        let _: Checked<()> = cx.error(group.name.span, "a 3D project has no sounds yet");
    }
}
