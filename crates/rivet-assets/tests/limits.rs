//! What the packer refuses, and exactly where each budget ends.

mod common;

use std::time::{Duration, Instant};

use common::{picture, shade, solid};
use rivet_assets::{AssetError, Packed, Packer, Picture, TileSetId, font};
use rivet_mir::Target;

/// Packs sheets adding up to `tiles` playfield tiles and `sprites` 16x16
/// sprite frames of different pixels.
fn pack(target: Target, tiles: u32, sprites: u32) -> Result<Packed, AssetError> {
    let mut packer = Packer::new(target);
    let mut left = tiles;
    while left > 0 {
        let n = left.min(128);
        packer.tiles("level", &solid(n * 8, 8))?;
        left -= n;
    }
    // Each frame spells its number in its first 16 pixels, so none repeats.
    let numbered = |first: u32| {
        picture(16 * 256, 16, move |x, y| {
            let number = first + x / 16;
            shade(u32::from(y == 0 && number >> (x % 16) & 1 == 1))
        })
    };
    // A sheet is at most 1024 pixels wide, so 64 frames a row.
    let mut left = sprites;
    let mut first = 0;
    while left > 0 {
        let n = left.min(64);
        let sheet = numbered(first);
        let cut = picture(n * 16, 16, |x, y| {
            sheet.pixels[(y * sheet.width + x) as usize]
        });
        packer.sprite("hero", &cut, 16, 16)?;
        left -= n;
        first += n;
    }
    packer.finish()
}

fn assert_over(result: Result<Packed, AssetError>, expected: &str) {
    let message = result.expect_err("over budget").to_string();
    assert!(message.starts_with(expected), "{message}");
}

#[test]
fn mega_drive_tiles_end_at_the_first_tile_map() {
    // 1536 tiles with the blank one.
    assert!(pack(Target::MegaDrive, 1535, 0).is_ok());
    assert_over(pack(Target::MegaDrive, 1536, 0), "1 tiles too many");
    assert!(pack(Target::MegaDrive, 1535 - 40, 10).is_ok());
    assert_over(pack(Target::MegaDrive, 1535 - 39, 10), "1 tiles too many");
}

#[test]
fn pc_has_a_playfield_budget_and_a_total_budget() {
    assert!(pack(Target::Pc, 1023, 0).is_ok());
    assert_over(pack(Target::Pc, 1024, 0), "1 tiles too many");
    assert!(pack(Target::Pc, 1023, 320).is_ok());
    assert_over(pack(Target::Pc, 1023, 321), "4 tiles too many");
}

#[test]
fn snes_has_separate_playfield_and_sprite_budgets() {
    let full = pack(Target::Snes, 1023, 128).unwrap();
    assert_eq!(full.assets.sprite_tiles.len(), 512 * 32);
    assert_over(pack(Target::Snes, 1024, 0), "1 tiles too many");
    // The 129th block starts row 32, ending at tile 529.
    assert_over(pack(Target::Snes, 0, 129), "18 tiles too many");
}

#[test]
fn a_canvas_takes_its_tiles_twice() {
    let pack = |target, tiles: u32| {
        let mut packer = Packer::new(target);
        packer.canvas(224, 128, &[1, 2, 1]).unwrap();
        packer.tiles("level", &solid(tiles * 8, 8)).unwrap();
        packer.finish()
    };
    let full = pack(Target::Snes, 127).expect("896 tiles, the blank one and 127");
    let canvas = full.assets.canvas;
    assert_eq!((canvas.width, canvas.height), (28, 16));
    assert_eq!(full.inks[0], full.inks[2], "the same colour is there once");
    assert_ne!(full.inks[0], full.inks[1]);
    assert_over(pack(Target::Snes, 128), "1 tiles too many");
    assert_over(pack(Target::Pc, 128), "1 tiles too many");
    assert!(pack(Target::MegaDrive, 128).is_ok());
}

#[test]
fn budget_errors_name_the_largest_sheets() {
    let mut packer = Packer::new(Target::Pc);
    // Every tile spells its number inside a corner, so none repeats.
    let sky = picture(1024, 512, |x, y| {
        let (dx, dy) = (x % 8, y % 8);
        let number = y / 8 * 128 + x / 8;
        let bit = (dy * 7 + dx).saturating_sub(8);
        shade(u32::from(
            dx == 0 || dy == 0 || bit < 13 && number >> bit & 1 == 1,
        ))
    });
    packer.tiles("sky", &sky).unwrap();
    packer.tiles("dot", &solid(8, 8)).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    assert!(message.contains("`sky` (8192 tiles), `dot` (1 tiles)"));
}

#[test]
fn a_sprite_holds_fifteen_colours_after_conversion() {
    let colours = |n: u32| picture(64, 8, move |x, _| shade(x % n));
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        assert!(packer.sprite("ok", &colours(15), 8, 8).is_ok());
        let message = packer.sprite("rainbow", &colours(16), 8, 8).unwrap_err();
        let message = message.to_string();
        assert!(message.contains("`rainbow` uses 16 different colours"));
        assert!(message.contains(target.title()), "{message}");
    }
    // 32 greys are 32 colours on the PC but only 8 on the Mega Drive.
    let greys = picture(32, 8, |x, _| {
        let v = (x * 255 / 31) as u8;
        [v, v, v, 255]
    });
    let pack = |target| Packer::new(target).sprite("g", &greys, 8, 8).map(|_| ());
    assert!(pack(Target::Pc).is_err());
    assert!(pack(Target::MegaDrive).is_ok());
}

#[test]
fn too_many_palettes_are_reported_with_the_sheets() {
    let mut packer = Packer::new(Target::MegaDrive);
    for i in 0..5 {
        let sheet = picture(120, 8, |x, _| shade(i * 12 + x / 8));
        packer.tiles(&format!("zone{i}"), &sheet).unwrap();
    }
    let message = packer.finish().unwrap_err().to_string();
    assert!(message.contains("`zone0` (15 colours)"), "{message}");
    assert!(message.contains("`zone4`"), "{message}");
}

#[test]
fn sprites_have_palettes_of_their_own_where_the_machine_has_them() {
    // Different on every machine for `n` in 0..216.
    let color = |n: u32| {
        let level = |v: u32| (v % 6 * 51) as u8;
        [level(n), level(n / 6), level(n / 36), 255]
    };
    // As many colours as `cells` and `sprites` palettes hold.
    let pack = |target, cells: u32, sprites: u32| {
        let mut packer = Packer::new(target);
        for i in 0..cells + sprites {
            let sheet = picture(120, 8, |x, _| color(i * 15 + x / 8));
            if i < cells {
                packer.tiles(&format!("zone{i}"), &sheet)?;
            } else {
                packer.sprite(&format!("hero{i}"), &sheet, 8, 8)?;
            }
        }
        packer.finish()
    };
    for target in [Target::Pc, Target::Snes] {
        let packed = pack(target, 7, 4).unwrap();
        let palettes: Vec<u8> = packed.assets.sprites.iter().map(|s| s.palette).collect();
        assert_eq!(palettes, [7, 8, 9, 10]);
        assert_eq!(packed.assets.palette.len(), 176);
        let used = packed.assets.palette.iter().filter(|&&c| c != 0).count();
        assert!(used >= 11 * 15 - 1, "{used} colours"); // One of them may be black.
        let message = pack(target, 8, 1).unwrap_err().to_string();
        assert!(
            message.starts_with("the tiles need more than 7 palettes"),
            "{message}"
        );
        assert!(!message.contains("hero"), "{message}");
        let message = pack(target, 1, 5).unwrap_err().to_string();
        assert!(
            message.starts_with("the sprites need more than 4 palettes"),
            "{message}"
        );
        assert!(!message.contains("zone"), "{message}");
    }
    assert!(pack(Target::MegaDrive, 2, 2).is_ok());
    let message = pack(Target::MegaDrive, 3, 2).unwrap_err().to_string();
    assert!(
        message.starts_with("the graphics need more than 4 palettes"),
        "{message}"
    );
}

#[test]
fn badly_shaped_sheets_are_refused() {
    let mut packer = Packer::new(Target::Pc);
    let lying = Picture {
        width: 16,
        height: 16,
        pixels: vec![[0; 4]; 3],
    };
    let huge = Picture {
        width: u32::MAX,
        height: u32::MAX,
        pixels: Vec::new(),
    };
    for bad in [&solid(12, 8), &solid(8, 12), &lying, &huge] {
        assert!(packer.tiles("t", bad).is_err());
        assert!(packer.sprite("s", bad, 8, 8).is_err());
    }
    assert!(lying.encode_png().is_err());
    assert!(huge.encode_png().is_err());

    let sheet = solid(128, 128);
    for (w, h) in [(0, 8), (8, 12), (72, 8), (24, 8), (8, 48)] {
        assert!(packer.sprite("s", &sheet, w, h).is_err(), "{w}x{h}");
    }
    let many = solid(1024, 24);
    let message = packer.sprite("many", &many, 8, 8).unwrap_err();
    assert!(message.to_string().contains("384 frames"));
}

#[test]
fn only_256_sprite_images_fit() {
    let mut packer = Packer::new(Target::Pc);
    for i in 0..256 {
        let id = packer.sprite("s", &solid(8, 8), 8, 8).unwrap();
        assert_eq!(usize::from(id.0), i);
    }
    assert!(packer.sprite("s", &solid(8, 8), 8, 8).is_err());
}

#[test]
fn the_font_is_a_sheet_every_target_takes() {
    let font = font();
    assert_eq!((font.width, font.height), (128, 48));
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let id = packer.tiles("font", &font).unwrap();
        let packed = packer.finish().unwrap();
        assert_eq!(packed.tile_sets[id.0].cells.len(), 96);
    }
    // Space is empty, every other glyph has ink, and every shadow stays in
    // its own cell: the first row and column of a cell are never shadow only.
    for c in 0..96u32 {
        let pixel =
            |x: u32, y: u32| font.pixels[((c / 16 * 8 + y) * 128 + c % 16 * 8 + x) as usize];
        let ink = |x, y| pixel(x, y) == [255; 4];
        let any_ink = (0..64).any(|i| ink(i % 8, i / 8));
        assert_eq!(any_ink, c != 0, "glyph {c}");
        for i in 0..8 {
            assert!(!ink(7, i) && !ink(i, 7), "glyph {c} leaves the 7x7 box");
            assert!(pixel(0, i)[3] == 0 || ink(0, i), "glyph {c}");
            assert!(pixel(i, 0)[3] == 0 || ink(i, 0), "glyph {c}");
        }
    }
}

/// Adds a tile sheet of 15 colours of its own for each name.
fn full_sheets(packer: &mut Packer, names: &[&str]) -> Vec<TileSetId> {
    let sheet = |(i, name): (usize, &&str)| {
        let first = i as u32 * 12;
        let picture = picture(120, 8, |x, _| shade(first + x / 8));
        packer.tiles(name, &picture).unwrap()
    };
    names.iter().enumerate().map(sheet).collect()
}

#[test]
fn a_stage_with_too_many_palettes_is_named_with_its_sheets_only() {
    let mut packer = Packer::new(Target::MegaDrive);
    let sheets = full_sheets(&mut packer, &["a", "b", "c", "d", "e"]);
    packer.stage("MEADOW", &sheets[..1], &[]).unwrap();
    packer.stage("CAVE", &sheets, &[]).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    assert!(
        message.starts_with("the graphics of stage `CAVE` need more than"),
        "{message}"
    );
    assert!(message.contains("`e` (15 colours)"), "{message}");
    let mut packer = Packer::new(Target::MegaDrive);
    let sheets = full_sheets(&mut packer, &["a", "b", "c", "d", "loose"]);
    packer.stage("CAVE", &sheets[..4], &[]).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    let loose = "`loose` (15 colours, in every stage as none names it)";
    assert!(message.contains(loose), "{message}");
    let mut packer = Packer::new(Target::MegaDrive);
    let sheets = full_sheets(&mut packer, &["a", "b", "c", "d", "e", "other"]);
    packer.stage("CAVE", &sheets[..5], &[]).unwrap();
    packer.stage("MEADOW", &sheets[5..], &[]).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    assert!(!message.contains("other"), "{message}");
}

#[test]
fn a_shared_sheet_in_the_way_is_named_when_each_stage_fits() {
    // `d` gets the palette that is free next to `a`, `b` and `c`, and so does
    // `e`; then they meet.
    let mut packer = Packer::new(Target::MegaDrive);
    let s = full_sheets(&mut packer, &["a", "b", "c", "d", "e"]);
    packer.stage("ONE", &[s[0], s[1], s[2], s[3]], &[]).unwrap();
    packer.stage("TWO", &[s[0], s[1], s[2], s[4]], &[]).unwrap();
    packer.stage("BOTH", &[s[3], s[4]], &[]).unwrap();
    let message = packer.finish().unwrap_err().to_string();
    assert!(message.starts_with("each stage fits"), "{message}");
    let culprit = "`a` (15 colours) is in the way, shown in stages `ONE`, `TWO`";
    assert!(message.contains(culprit), "{message}");
}

#[test]
fn many_sheets_that_do_not_fit_together_are_refused_soon() {
    // 896 sheets, each in two of 128 stages: 14 a stage, two to a palette. An
    // editor asks for the problems again after every change, so the packer must
    // not try to do without each of the sheets in turn.
    const STAGES: usize = 128;
    let mut packer = Packer::new(Target::Pc);
    let mut stages = vec![Vec::new(); STAGES];
    for sheet in 0..STAGES * 7 {
        let color = |x: u32| {
            let n = (sheet as u32 * 6 + x).wrapping_mul(2_654_435) % 32_749;
            [n, n >> 5, n >> 10].map(|part| (part % 32 * 8) as u8)
        };
        let picture = picture(8, 8, |x, _| {
            let [r, g, b] = color(x % 6);
            [r, g, b, 255]
        });
        let id = packer.tiles("sheet", &picture).unwrap();
        let (n, turn) = (sheet % STAGES, sheet / STAGES);
        stages[n].push(id);
        stages[(n * [5, 11, 37, 77, 101, 115, 23][turn] + 9) % STAGES].push(id);
    }
    for sheets in &stages {
        packer.stage("STAGE", sheets, &[]).unwrap();
    }
    let start = Instant::now();
    let message = packer.finish().unwrap_err().to_string();
    assert!(message.starts_with("each stage fits"), "{message}");
    let took = start.elapsed();
    assert!(took < Duration::from_secs(20), "it took {took:?}");
}
