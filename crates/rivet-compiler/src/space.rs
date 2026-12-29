//! What a 3D project has instead of the graphics of a 2D one, and what neither
//! has of the other.

use std::collections::{BTreeSet, HashMap, HashSet};

use rivet_assets::{letter_lefts, letter_widths};
use rivet_mir::Kind;
use rivet_mir::assets::{Assets, Glyphs, LETTERS};
use rivet_mir::space::{Face, Mesh, Mix, Space, UNIT};
use rivet_space::Shapes;
use rivet_syntax::ast::File;

use crate::assets::{self, Graphics, MANIFEST};
use crate::context::{Context, Symbol};
use crate::declared::{self, Declared};
use crate::figures::Figures;
use crate::levels::Levels;
use crate::meshes::Meshes;
use crate::pictures::Shown;
use crate::types::Type;
use crate::{Files, Options, builtins, companies};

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
    let mut found = Members::new();
    let mut stages = Vec::new();
    for asset in items.filter_map(declared::asset) {
        let members = match asset.constructor.text.as_str() {
            "mesh" => meshes.declare(cx, files, asset),
            "texture" => meshes.declare_boards(cx, files, asset),
            "figure" => figures.declare(cx, files, asset, &mut meshes),
            "level" => levels.declare(cx, files, asset, &mut meshes),
            // They wait until all that they name is there.
            "stage" => {
                stages.push(asset);
                continue;
            }
            _ => {
                refuse(cx, asset);
                Vec::new()
            }
        };
        found.insert(&asset.variable.name.text, members);
    }
    let stages = self::stages(cx, &stages, &found);
    constants(cx, &meshes);
    moving(cx, &meshes.shapes);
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
        let glyphs = rivet_assets::glyphs(&picture, cx.target);
        let glyphs = assets::asset_result(cx, MANIFEST, glyphs)?;
        Ok((glyphs, letter_widths(&picture), letter_lefts(&picture)))
    });
    let (glyphs, widths, lefts) =
        glyphs.unwrap_or_else(|_| (Glyphs::default(), vec![8; LETTERS], vec![0; LETTERS]));
    Graphics {
        assets: Assets {
            space: Space {
                glyphs,
                textures: meshes.shapes.textures,
                meshes: meshes.shapes.meshes,
                stages,
                moving: meshes.shapes.moving,
                blanks: options.blanks(),
            },
            ..Assets::default()
        },
        font: 0,
        letters: 0,
        letters_taken: vec![0],
        shown: Shown::default(),
        widths,
        lefts,
        tails: vec![0; LETTERS],
        inks: Vec::new(),
    }
}

/// The meshes that each asset has, by its name.
type Members<'a> = HashMap<&'a str, Vec<usize>>;

/// Declares the stages, in the order they are written, and says which meshes are only there
/// in each. What is also in an asset that no stage names is always there.
fn stages<'a>(cx: &mut Context<'a>, stages: &[Declared<'a>], found: &Members<'a>) -> Vec<Vec<u16>> {
    if let Some(one) = stages.get(Assets::MAX_STAGES) {
        let message = format!("a program has at most {} stages", Assets::MAX_STAGES);
        let _ = cx.error::<()>(one.constructor.span, message);
    }
    for (number, asset) in stages.iter().enumerate() {
        let _ = asset.typed(cx, Type::Stage);
        cx.declare(
            &asset.variable.name,
            Symbol::number(Type::Stage, number as i32),
        );
    }
    let companies = companies::of(cx, stages);
    let mut named = HashSet::new();
    let mut own: Vec<BTreeSet<usize>> = Vec::new();
    for company in &companies {
        let mut list = BTreeSet::new();
        for member in &company.own {
            let known = found.get_key_value(member.text.as_str());
            let Some((name, meshes)) = known else {
                let _ = cx.not_for_stage(member, "`level`, `figure`, `mesh`, `texture` or `stage`");
                continue;
            };
            named.insert(*name);
            list.extend(meshes);
        }
        own.push(list);
    }
    let lists = companies.iter().map(|company| {
        let lists = company.stages.iter().flat_map(|stage| &own[*stage]);
        lists.copied().collect::<BTreeSet<_>>()
    });
    let others = found.iter().filter(|(name, _)| !named.contains(*name));
    let always: HashSet<usize> = others.flat_map(|(_, meshes)| meshes).copied().collect();
    let only = |list: BTreeSet<usize>| {
        let numbers = list.into_iter().filter(|number| !always.contains(number));
        numbers.map(|number| number as u16).collect()
    };
    lists.map(only).collect()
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

/// Tells the prelude of each texture that moves how many columns of frames it has, how many
/// frames, and for how long one is seen.
fn moving(cx: &mut Context<'_>, shapes: &Shapes) {
    let numbers = shapes.moving.iter().flat_map(|moving| {
        // Each of them was checked when it was loaded.
        let [columns, rows] = moving.grid(&shapes.textures).unwrap_or([1, 1]);
        [columns, columns * rows, moving.pace.into()].map(i32::from)
    });
    let mut data: Vec<i32> = numbers.collect();
    let count = shapes.moving.len() as i32;
    // At least one number, as there is no table without any.
    data.resize(data.len().max(1), 0);
    let len = data.len() as u16;
    let table = cx.table("__MOVING".into(), Type::U16.mir(), data);
    for (name, symbol) in [
        ("__MOVING", Symbol::table(Type::U16, table, len)),
        ("__MOVING_COUNT", Symbol::number(Type::U16, count)),
    ] {
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
}

/// The texture that is on a board, the corner of the part that it shows, its width and
/// height, and how it is mixed. Nobody asks for that of another mesh.
fn picture(board: &Mesh) -> [i32; 6] {
    let face = board.faces.first();
    let shown = |face: &Face| {
        let [first, _, last, ..] = face.corners.as_slice() else {
            return None;
        };
        // A corner is on the last pixel that is seen.
        let side = |axis: usize| i32::from(last.place[axis]) - i32::from(first.place[axis]) + 1;
        let [left, top] = first.place.map(i32::from);
        // Other meshes can have it mirrored, which would be less than nothing.
        let [width, height] = [side(0), side(1)];
        let is_seen = width > 0 && height > 0;
        let mix = Mix::number(face.mix).into();
        is_seen.then_some([face.texture?.into(), left, top, width, height, mix])
    };
    face.and_then(shown).unwrap_or_default()
}

/// [`Mesh::reach`] as a `fix`.
pub fn reach(mesh: &Mesh) -> i32 {
    (mesh.reach() * f64::from(0x1_0000 / UNIT)).ceil() as i32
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
        _ => Type::Tile,
    };
    cx.declare(&asset.variable.name, Symbol::number(ty, 0));
}
