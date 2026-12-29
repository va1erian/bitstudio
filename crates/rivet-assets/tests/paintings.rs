//! Sheets that are looked up tile by tile, and stages that take turns in video
//! memory.

mod common;

use common::{picture, shade};
use rivet_assets::{Packer, Picture};
use rivet_mir::Target;

/// The tile and the palette of a cell.
fn parts(target: Target, cell: u16) -> (u16, u16) {
    let (bits, tiles) = if target == Target::MegaDrive {
        (13, 0x7FF)
    } else {
        (10, 0x3FF)
    };
    (cell & tiles, cell >> bits & 3)
}

/// Four tiles of 15 colours each, 60 in all.
fn rainbow() -> Picture {
    picture(32, 8, |x, y| shade(x / 8 * 15 + (x % 8 + y * 8) % 15))
}

#[test]
fn a_sheet_may_have_a_palette_for_each_tile() {
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let id = packer.tiles("rainbow", &rainbow()).unwrap();
        let packed = packer.finish().unwrap();
        let set = &packed.tile_sets[id.0];
        assert!(!set.consecutive);
        let mut palettes: Vec<_> = set.cells.iter().map(|c| parts(target, *c).1).collect();
        palettes.sort_unstable();
        assert_eq!(palettes, [0, 1, 2, 3], "{}", target.title());
    }
}

#[test]
fn a_tile_has_no_more_colours_than_a_palette() {
    let mut packer = Packer::new(Target::Pc);
    let busy = picture(8, 8, |x, y| shade((x + y * 8) % 16));
    let few = picture(16, 8, |x, _| shade(x));
    assert!(packer.tiles("busy", &busy).is_err());
    assert!(packer.tiles("few", &few).is_ok());
}

/// 32 by `rows` tiles that repeat one crooked tile, mirrored in every column
/// but the first of four, with blank ones between.
fn wallpaper(rows: u32) -> Picture {
    picture(256, rows * 8, |x, y| {
        let (column, mut dx) = (x / 8 % 4, x % 8);
        if column == 3 {
            return [0; 4];
        }
        let mut dy = y % 8;
        if column >= 1 {
            dx = 7 - dx;
        }
        if column == 2 {
            dy = 7 - dy;
        }
        shade(1 + u32::from(dx > dy) + u32::from(dx == 0) * 2)
    })
}

#[test]
fn a_painting_shares_the_tiles_that_it_repeats() {
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let small = packer.tiles("small", &wallpaper(8)).unwrap();
        let large = packer.tiles("large", &wallpaper(9)).unwrap();
        let packed = packer.finish().unwrap();
        // 256 tiles are still a list that a program may count through.
        let list = &packed.tile_sets[small.0];
        assert!(list.consecutive);
        assert_eq!(list.cells[255], list.cells[0] + 255);
        let painting = &packed.tile_sets[large.0];
        assert!(!painting.consecutive);
        let first = painting.cells[0];
        let (flip_x, flip_y) = (target.cell_flip_x(), target.cell_flip_y());
        let row = [first, first | flip_x, first | flip_x | flip_y, 0];
        for (i, cell) in painting.cells.iter().enumerate() {
            assert_eq!(*cell, row[i % 4], "{} tile {i}", target.title());
        }
        // The blank tile, the list, and the one of the painting.
        assert_eq!(packed.assets.tiles.len(), (1 + 256 + 1) * 32);
    }
}

/// Tiles that spell their numbers from `first` on, in two colours of `hue`.
fn numbers(count: u32, first: u32, hue: u32) -> Picture {
    picture(count * 8, 8, move |x, y| {
        let set = (first + x / 8) >> y & 1 == 1 && x % 8 > 0;
        shade(hue + u32::from(set))
    })
}

#[test]
fn stages_reuse_video_memory_and_palettes() {
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let always = packer.tiles("always", &numbers(8, 0, 0)).unwrap();
        // Together they would need six palettes.
        let scenes = [15, 30, 45].map(|hue| {
            let colors = picture(128, 8, move |x, y| shade(hue + (x + y) % 15));
            packer.tiles("scene", &colors).unwrap()
        });
        for id in scenes {
            packer.stage("scene", &[id], &[]).unwrap();
        }
        let packed = packer.finish().unwrap();
        let first = |id: usize| parts(target, packed.tile_sets[id].cells[0]).0;
        assert_eq!(first(scenes[0].0), first(scenes[1].0));
        assert_eq!(first(scenes[0].0), first(scenes[2].0));
        assert_ne!(first(scenes[0].0), first(always.0));
        assert_eq!(packed.assets.stages.len(), 3);
        for stage in &packed.assets.stages {
            assert_eq!(stage.palette.len(), target.colors());
            let loaded: u16 = stage.tiles.iter().map(|load| load.count).sum();
            assert_eq!(loaded, 8 + 16, "{}", target.title());
        }
    }
}

#[test]
fn a_stage_that_does_not_fit_is_named() {
    let mut packer = Packer::new(Target::Pc);
    let small = packer.tiles("small", &numbers(8, 0, 0)).unwrap();
    let sheets: Vec<_> = (0..9)
        .map(|_| packer.tiles("part", &numbers(128, 0, 0)).unwrap())
        .collect();
    packer.stage("ROOM", &[small], &[]).unwrap();
    packer.stage("PLAIN", &sheets, &[]).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    assert!(message.contains("`PLAIN`"), "{message}");
}

/// `count` tiles of which none is another one or its mirror image, and empty
/// ones that fill the last row.
fn all_different(count: u32) -> Picture {
    picture(1024, count.div_ceil(128) * 8, move |x, y| {
        let (number, y) = (y / 8 * 128 + x / 8, y % 8);
        let set = match x % 8 {
            _ if number >= count => false,
            0 => false,
            1..4 => number >> y & 1 == 1,
            4..7 => number >> 8 >> y & 1 == 1,
            _ => y == 0,
        };
        shade(u32::from(set))
    })
}

#[test]
fn a_stage_takes_what_it_needs_of_the_tiles_for_letters() {
    // A Super Nintendo has no layer for letters that the back playfield shows as well.
    for (target, most) in [(Target::Snes, 1024), (Target::MegaDrive, 1536)] {
        let laid_out = |count: u32, shown: bool| {
            let mut packer = Packer::new(target);
            let picture = rivet_assets::font();
            let font = packer.tiles("font", &picture).unwrap();
            packer.letters(font, &picture, 200, shown, false).unwrap();
            let small = packer.tiles("small", &numbers(4, 1, 0)).unwrap();
            let large = packer.tiles("large", &all_different(count)).unwrap();
            packer.stage("MENU", &[small], &[]).unwrap();
            packer.stage("ROOM", &[large], &[]).unwrap();
            packer.finish()
        };
        // The blank tile, the picture and its empty tile reach 100 tiles into the letters'.
        let packed = laid_out(most - 102, false).unwrap();
        assert_eq!(packed.letters_taken, [0, 100]);
        assert_eq!(u32::from(packed.assets.lettering.first), most - 200);
        // The tiles of the font take 96 more.
        let packed = laid_out(most - 102 - 96, true).unwrap();
        assert_eq!(packed.letters_taken, [0, 100]);
        let error = laid_out(most - 2, false).unwrap_err().to_string();
        assert!(error.contains("stage `ROOM` leaves no tiles"), "{error}");
    }
}

/// The most pictures that playfields show, as many tiles of sprites and the most letters.
#[test]
fn a_pc_has_room_for_letters_beside_everything_else() {
    let mut packer = Packer::new(Target::Pc);
    let picture = rivet_assets::font();
    let font = packer.tiles("font", &picture).unwrap();
    packer.letters(font, &picture, 256, false, true).unwrap();
    let full = packer.tiles("full", &all_different(1022)).unwrap();
    let sprite = packer
        .sprite("sprite", &all_different(1024), 64, 64)
        .unwrap();
    packer.stage("ROOM", &[full], &[sprite]).unwrap();
    packer.finish().unwrap();
}

#[test]
fn letters_beside_the_pictures_take_nothing_from_them() {
    for (target, tiles, first, taken) in [
        (Target::Pc, 256, 1024, 0),
        // Behind the blank tile, which the last one of the most leaves no room for.
        (Target::Snes, 255, 1, 0),
        (Target::Snes, 256, 0, 1),
    ] {
        let mut packer = Packer::new(target);
        let picture = rivet_assets::font();
        let font = packer.tiles("font", &picture).unwrap();
        packer.letters(font, &picture, tiles, false, true).unwrap();
        // With the blank tile and an empty one, all there are.
        let full = packer.tiles("full", &all_different(1022)).unwrap();
        packer.stage("ROOM", &[full], &[]).unwrap();
        let packed = packer.finish().unwrap();
        let letters = &packed.assets.lettering;
        assert_eq!((letters.first, letters.tiles), (first, tiles), "{target:?}");
        assert_eq!(packed.letters_taken, [taken], "{target:?}");
        // Nothing takes a cell of one for a cell of the other.
        let is_letter = |cell: u16| (0..tiles).any(|n| packed.letter_cell + n == cell);
        let cells = &packed.tile_sets[full.0].cells;
        assert!(!cells.iter().any(|&cell| cell != 0 && is_letter(cell)));
    }
}
