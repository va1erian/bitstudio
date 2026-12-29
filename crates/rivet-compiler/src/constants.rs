//! What the prelude knows of the machine, the project and its files.

use rivet_mir::assets::LETTERS;
use rivet_mir::space::Lack;
use rivet_mir::{HalOp, Kind, Target, Ty};

use crate::context::{Context, Symbol};
use crate::lower::entity::GROUP;
use crate::types::Type;
use crate::{Options, assets, spill, texts, things};

/// Declares the constants the prelude is written with.
pub fn prelude_constants(
    cx: &mut Context<'_>,
    options: &Options,
    graphics: &assets::Graphics,
    levels: &[things::Level<'_>],
) {
    let most_things = things::most(levels);
    let widths = graphics.widths.iter().map(|w| i32::from(*w)).collect();
    let widths = cx.table("__WIDTHS".into(), Ty::U8, widths);
    let lefts = graphics.lefts.iter().map(|x| i32::from(*x)).collect();
    let lefts = cx.table("__LEFTS".into(), Ty::U8, lefts);
    let tails: Vec<i32> = graphics.tails.iter().map(|n| i32::from(*n)).collect();
    let has_tails = tails.iter().any(|&n| n > 0);
    let tails = cx.table("__TAILS".into(), Ty::U8, tails);
    let taken: Vec<i32> = graphics.letters_taken.iter().map(|&n| n.into()).collect();
    let (stages, at_first) = (taken.len() as u16, taken[0]);
    let taken = cx.table("__LETTERS_TAKEN".into(), Ty::U16, taken);
    // Of one at least, as no table is empty.
    let mut rooms: Vec<i32> = graphics
        .shown
        .leaves_room
        .iter()
        .map(|&r| r.into())
        .collect();
    let pictures = rooms.len();
    rooms.resize(pictures.max(1), 0);
    let room_count = rooms.len() as u16;
    let rooms = cx.table("__LEAVES_ROOM".into(), Ty::U8, rooms);
    let mut inks = vec![0];
    inks.extend(graphics.inks.iter().map(|&n| i32::from(n)));
    let ink_count = inks.len() as u16;
    let inks = cx.table("__INKS".into(), Ty::U8, inks);
    // 2^24 / n from 512 on; the first would not fit an `i16`.
    let reciprocals = (512..1024).map(|n| ((1 << 24) / n).min(0x7FFF)).collect();
    let reciprocals = cx.table("__RECIPROCALS".into(), Ty::I16, reciprocals);
    let (canvas_width, canvas_height) = cx.canvas.unwrap_or((0, 0));
    let constants = [
        (
            "__ENTITIES",
            Symbol::number(Type::U16, i32::from(options.entities)),
        ),
        ("__GROUP", Symbol::number(Type::U16, i32::from(GROUP))),
        (
            "__FONT",
            Symbol::number(Type::Tile, i32::from(graphics.font)),
        ),
        (
            "__TABLE_ENTRIES",
            Symbol::number(Type::U16, spill::TABLE_ENTRIES as i32),
        ),
        (
            "__FAR_TEXTS",
            Symbol::number(Type::U16, i32::from(texts::FAR)),
        ),
        (
            "__PLAYS_SCORES",
            Symbol::number(Type::Bool, options.target.plays_scores().into()),
        ),
        (
            "__CALLS_AT_BLANKS",
            Symbol::number(Type::Bool, options.target.calls_at_blanks().into()),
        ),
        (
            "__VOICES",
            Symbol::number(Type::U16, options.target.kind().voices() as i32),
        ),
        (
            "__SONG_VOICES",
            Symbol::number(Type::U16, options.target.kind().song_voices() as i32),
        ),
        (
            "__HAS_LAYERS",
            Symbol::number(Type::Bool, (options.target.kind() == Kind::Space).into()),
        ),
        (
            // In 3D projects there are buttons in the byte that would say it.
            "__PADS_SAY_AGAIN",
            Symbol::number(Type::Bool, (options.target.kind() == Kind::Flat).into()),
        ),
        (
            "__SAVES_ON_CARD",
            Symbol::number(Type::Bool, options.target.saves_on_card().into()),
        ),
        (
            "__SAVE_COPY",
            Symbol::number(Type::U16, options.target.kind().save_copy() as i32),
        ),
        (
            "__SHOWS_HALF",
            Symbol::number(Type::Bool, (options.blanks() == 2).into()),
        ),
        (
            "__TELLS_LACKS",
            Symbol::number(Type::Bool, HalOp::Lack.is_on(options.target).into()),
        ),
        (
            "__LACKS_LAMP",
            Symbol::number(Type::U8, Lack::Lamp.number().into()),
        ),
        (
            "__LACKS_MOVEMENT",
            Symbol::number(Type::U8, Lack::Movement.number().into()),
        ),
        // At least one, for the array that is as long.
        (
            "__LETTER_TILES",
            Symbol::number(Type::U16, i32::from(cx.letter_tiles.max(1))),
        ),
        (
            "__LETTERS",
            Symbol::number(Type::Tile, i32::from(graphics.letters)),
        ),
        ("__LETTERS_TAKEN", Symbol::table(Type::U16, taken, stages)),
        // A variable cannot begin as an element of a table.
        (
            "__LETTERS_TAKEN_AT_FIRST",
            Symbol::number(Type::U16, at_first),
        ),
        (
            "__HAS_PICTURES",
            Symbol::number(Type::Bool, (pictures > 0).into()),
        ),
        (
            "__FIRST_PICTURE",
            Symbol::number(Type::U8, graphics.shown.first.into()),
        ),
        (
            "__LEAVES_ROOM",
            Symbol::table(Type::Bool, rooms, room_count),
        ),
        ("__TAILS", Symbol::table(Type::U8, tails, LETTERS as u16)),
        ("__HAS_TAILS", Symbol::number(Type::Bool, has_tails.into())),
        ("__INKS", Symbol::table(Type::U8, inks, ink_count)),
        ("__RECIPROCALS", Symbol::table(Type::I16, reciprocals, 512)),
        (
            "__CANVAS_WIDTH",
            Symbol::number(Type::U16, canvas_width.into()),
        ),
        (
            "__CANVAS_HEIGHT",
            Symbol::number(Type::U16, canvas_height.into()),
        ),
        ("__WIDTHS", Symbol::table(Type::U8, widths, LETTERS as u16)),
        ("__LEFTS", Symbol::table(Type::U8, lefts, LETTERS as u16)),
        (
            "__THINGS",
            Symbol::number(Type::Bool, (most_things > 0).into()),
        ),
        (
            "__MOST_THINGS",
            Symbol::number(Type::U16, most_things.max(1) as i32),
        ),
        (
            "__LEVEL_COUNT",
            Symbol::number(Type::U16, levels.len() as i32),
        ),
    ];
    let tables = cx.pools.spill.split(cx);
    let tables = tables.map(|(name, n)| (name, Symbol::number(Type::U16, n.into())));
    for (name, symbol) in constants.into_iter().chain(tables) {
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
}

/// Tells the prelude whether effects that are samples have a voice of their own.
pub fn sampled_constants(cx: &mut Context<'_>) {
    let apart = cx.target == Target::MegaDrive && cx.instruments.has_samples();
    let symbol = Symbol::number(Type::Bool, apart.into());
    let entry = (symbol, crate::PRELUDE_FILE);
    cx.symbols.insert("__SAMPLES_APART", entry);
}
