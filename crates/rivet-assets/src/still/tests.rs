use rivet_mir::assets::SNES_STILL_MAP;

use super::*;
use crate::encode::TILE_BYTES;

/// Light and colours that go over into each other, and black bars of a row.
fn picture(width: u32, height: u32) -> Picture {
    let pixel = |x: u32, y: u32| {
        if y < 8 || y + 8 >= height {
            return [0, 0, 0, 255];
        }
        let part = |value: u32| (value % 256) as u8;
        [
            part(x * 255 / width),
            part(y * 255 / height),
            part(255 - x * y / 300),
            255,
        ]
    };
    let rows = (0..height).flat_map(|y| (0..width).map(move |x| pixel(x, y)));
    Picture {
        width,
        height,
        pixels: rows.collect(),
    }
}

fn converted(target: Target, height: u32, kept: &Kept) -> Converted {
    let screen = Screen::new("it", &picture(320, height), target).unwrap();
    let converted = screen.convert("it", target, kept).unwrap();
    assert!(converted.still.is_valid(target));
    converted
}

/// Video memory with a mark on every byte that nothing was sent to.
fn memory(converted: &Converted) -> Vec<Option<u8>> {
    let mut memory = vec![None; 0x1_0000];
    for load in &converted.loads {
        let [from, to, count] = [load.from, load.to, load.count].map(usize::from);
        let bytes = &converted.bytes[from * TILE_BYTES..][..count * TILE_BYTES];
        for (at, &byte) in (to * TILE_BYTES..).zip(bytes) {
            assert_eq!(memory[at].replace(byte), None, "{at:x} is sent twice");
        }
    }
    memory
}

fn word(memory: &[Option<u8>], at: usize) -> u16 {
    u16::from_be_bytes([memory[at], memory[at + 1]].map(|byte| byte.expect("it was sent")))
}

/// The letters of a game: tiles and colours that stay.
fn letters(target: Target) -> Kept {
    Kept {
        tiles: vec![1..97, 0x3C0..0x400],
        colors: vec![
            (17, target.color([255; 3])),
            (18, target.color([255, 0, 0])),
        ],
        letter_layer: true,
    }
}

#[test]
fn sizes_that_a_machine_cannot_show_are_told() {
    let new = |width, height, target| {
        let made = Screen::new("picture `P`", &picture(width, height), target);
        made.map(|screen| screen.rows()).map_err(|e| e.to_string())
    };
    assert_eq!(new(320, 224, Target::Snes), Ok(28));
    assert_eq!(new(256, 184, Target::Snes), Ok(23));
    assert_eq!(
        new(256, 224, Target::MegaDrive).unwrap_err(),
        "picture `P` is 256 pixels wide; it must be 320"
    );
    assert_eq!(
        new(300, 224, Target::Snes).unwrap_err(),
        "picture `P` is 300 pixels wide; it must be 320, or 256 for the Super Nintendo alone"
    );
    for height in [4, 192, 220, 232] {
        assert_eq!(
            new(320, height, Target::Pc).unwrap_err(),
            format!(
                "picture `P` is {height} pixels high; it must be 224, or a multiple of 8 up to \
                 184 to leave room for text below it"
            )
        );
    }
}

#[test]
fn a_pc_has_the_picture_as_it_is() {
    let converted = converted(Target::Pc, 184, &Kept::default());
    let flat: Vec<u8> = picture(320, 184)
        .pixels
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    assert_eq!(converted.still.pixels, flat);
    assert!(converted.bytes.is_empty() && converted.loads.is_empty());
}

#[test]
fn nothing_goes_where_text_is() {
    for target in [Target::MegaDrive, Target::Snes] {
        let kept = letters(target);
        let converted = converted(target, 184, &kept);
        let memory = memory(&converted);
        let sent = |bytes: std::ops::Range<usize>| memory[bytes].iter().any(Option::is_some);
        assert!(
            !sent(0..97 * 32) && !sent(0x3C0 * 32..0x400 * 32),
            "{target:?}"
        );
        if target == Target::Snes {
            // The maps of the front layer and of letters, and the tiles of those.
            assert!(!sent(0x8000..0x9000) && !sent(0xA000..0xC000));
            assert_eq!(converted.still.colors[17], 0x7FFF);
            assert_eq!(converted.still.colors[0], 0);
        } else {
            assert!(!sent(0xC000..0xD000), "the front plane");
            assert_eq!(converted.palette[17..19], [0x0EEE, 0x000E]);
        }
    }
}

/// What a Mega Drive makes of the memory: each pixel's colour as `shades.rs` has them.
fn seen_on_a_mega_drive(converted: &Converted) -> Vec<Rgb> {
    let memory = memory(converted);
    let nibble = |tile: usize, x: usize, y: usize| {
        let byte = memory[tile * 32 + y * 4 + x / 2].unwrap_or(0);
        if x.is_multiple_of(2) {
            byte >> 4
        } else {
            byte & 15
        }
    };
    let rows = usize::from(converted.still.rows);
    let mut lights = vec![0; 320 * rows * 8];
    let mut at = 0xD800;
    loop {
        let [y, size, attributes, x] = [0, 2, 4, 6].map(|part| word(&memory, at + part));
        if y > 0 {
            assert_eq!((size >> 8, attributes >> 13), (13, 7));
            for (dx, dy) in (0..16).flat_map(|dy| (0..32).map(move |dx| (dx, dy))) {
                let tile = usize::from(attributes & 0x7FF) + dx / 8 * 2 + dy / 8;
                let (x, y) = (usize::from(x) - 128 + dx, usize::from(y) - 128 + dy);
                let light = nibble(tile, dx % 8, dy % 8);
                if light > 0 {
                    lights[y * 320 + x] = light;
                }
            }
        }
        match usize::from(size & 0x7F) {
            0 => break,
            next => at = 0xD800 + next * 8,
        }
    }
    let pixel = |x: usize, y: usize| {
        let cell = word(&memory, 0xE000 + (y / 8 * 64 + x / 8) * 2);
        let entry = nibble(usize::from(cell & 0x7FF), x % 8, y % 8);
        let color = converted.palette[usize::from(cell >> 13 & 3) * 16 + usize::from(entry)];
        let shade = match (cell >> 15, lights[y * 320 + x]) {
            (0, 0) | (_, 15) => shades::SHADOW,
            (1, 14) => shades::HIGHLIGHT,
            _ => shades::NORMAL,
        };
        shades::native_levels(if entry == 0 { 0 } else { color }).map(|l| shades::shown(shade, l))
    };
    (0..rows * 8)
        .flat_map(|y| (0..320).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect()
}

fn seen_on_a_super_nintendo(converted: &Converted) -> Vec<Rgb> {
    let memory = memory(converted);
    let pixel = |x: usize, y: usize| {
        let cell = word(
            &memory,
            2 * usize::from(SNES_STILL_MAP) + (y / 8 * 32 + x / 8) * 2,
        );
        let tile = usize::from(cell.swap_bytes()) * 64;
        let bit = |plane: usize| {
            let byte = memory[tile + plane / 2 * 16 + y % 8 * 2 + plane % 2].expect("a tile");
            usize::from(byte >> (7 - x % 8) & 1) << plane
        };
        let color = converted.still.colors[(0..8).map(bit).sum::<usize>()];
        Target::Snes.shown(color).map(i32::from)
    };
    let rows = usize::from(converted.still.rows);
    (0..rows * 8)
        .flat_map(|y| (0..256).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect()
}

/// The mean difference of red, green and blue between blocks of 4x4 pixels.
fn difference(a: &[Rgb], b: &[Rgb], width: usize) -> f64 {
    let block = |all: &[Rgb], x: usize, y: usize, part: usize| {
        let lines = (0..4).map(|line| &all[(y + line) * width + x..][..4]);
        lines.flatten().map(|pixel| pixel[part]).sum::<i32>()
    };
    let height = a.len() / width;
    let mut sum = 0;
    for (x, y) in (0..height / 4).flat_map(|y| (0..width / 4).map(move |x| (x * 4, y * 4))) {
        let parts = (0..3).map(|part| block(a, x, y, part).abs_diff(block(b, x, y, part)));
        sum += parts.sum::<u32>();
    }
    f64::from(sum) / (3 * a.len()) as f64
}

#[test]
fn what_the_consoles_show_is_near_the_picture() {
    let near = |target: Target, seen: fn(&Converted) -> Vec<Rgb>, most: f64| {
        let screen = Screen::new("it", &picture(320, 224), target).unwrap();
        let converted = screen.convert("it", target, &Kept::default()).unwrap();
        let shown = seen(&converted);
        let far = difference(&shown, &screen.pixels, screen.width());
        assert!(far < most, "{target:?}: {far}");
        assert!(
            shown[..screen.width() * 8]
                .iter()
                .all(|&pixel| pixel == [0; 3])
        );
        let mut colors = shown;
        colors.sort_unstable();
        colors.dedup();
        colors.len()
    };
    // It has 61 without shadow and highlight.
    assert!(near(Target::MegaDrive, seen_on_a_mega_drive, 6.0) > 61);
    assert!(near(Target::Snes, seen_on_a_super_nintendo, 2.0) > 200);
}

#[test]
fn a_picture_that_finds_no_room_says_how_much_is_missing() {
    let kept = Kept {
        tiles: std::iter::once(1..1000).collect(),
        ..Kept::default()
    };
    for target in [Target::MegaDrive, Target::Snes] {
        let screen = Screen::new("it", &picture(320, 224), target).unwrap();
        let error = screen.convert("it", target, &kept).unwrap_err().to_string();
        assert!(error.starts_with("it: it takes "), "{error}");
    }
}
