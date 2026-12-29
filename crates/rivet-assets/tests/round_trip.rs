//! Converts sheets for every target and reads the tiles back as pixels.

mod common;

use common::{picture, shade, solid};
use rivet_assets::{Packed, Packer, Picture, SpriteId, TileSetId};
use rivet_mir::Target;
use rivet_mir::assets::SpriteImage;

/// The colour numbers of tile `n`, row by row.
fn decode(target: Target, tiles: &[u8], n: usize) -> [u8; 64] {
    let bytes = &tiles[n * 32..][..32];
    std::array::from_fn(|i| {
        let (x, y) = (i % 8, i / 8);
        if target == Target::Snes {
            let bit = |at: usize| bytes[at] >> (7 - x) & 1;
            bit(2 * y) | bit(2 * y + 1) << 1 | bit(16 + 2 * y) << 2 | bit(17 + 2 * y) << 3
        } else {
            bytes[y * 4 + x / 2] >> (4 * (1 - x % 2)) & 15
        }
    })
}

/// A busy pattern with transparent pixels; `seed` tells sheets apart.
fn pattern(width: u32, height: u32, seed: u32) -> Picture {
    picture(width, height, |x, y| {
        let n = (x * 7 + y * 13 + x * y / 3 + seed) % 16;
        if n == 0 {
            [200, 200, 200, 127]
        } else {
            shade(n)
        }
    })
}

/// Checks that the colour number drawn at a pixel shows the source colour.
fn assert_pixel(target: Target, packed: &Packed, palette: usize, number: u8, source: [u8; 4]) {
    if source[3] < 128 {
        assert_eq!(number, 0);
    } else {
        assert_ne!(number, 0);
        let color = packed.assets.palette[palette * 16 + usize::from(number)];
        assert_eq!(color, target.color([source[0], source[1], source[2]]));
    }
}

fn check_tile_set(target: Target, packed: &Packed, id: TileSetId, source: &Picture) {
    let cells = &packed.tile_sets[id.0].cells;
    let columns = source.width / 8;
    assert_eq!(cells.len() as u32, columns * source.height / 8);
    let palette_bits = if target == Target::MegaDrive { 13 } else { 10 };
    for (i, &cell) in cells.iter().enumerate() {
        assert_eq!(cell, cells[0] + i as u16, "cells must be consecutive");
        let palette = usize::from(cell >> palette_bits & 3);
        let tile = usize::from(cell & ((1 << palette_bits) - 1));
        assert_eq!(cell, target.cell(tile as u16, palette as u16));
        for (p, number) in decode(target, &packed.assets.tiles, tile)
            .into_iter()
            .enumerate()
        {
            let x = i as u32 % columns * 8 + p as u32 % 8;
            let y = i as u32 / columns * 8 + p as u32 / 8;
            let pixel = source.pixels[(y * source.width + x) as usize];
            assert_pixel(target, packed, palette, number, pixel);
        }
    }
}

/// Rebuilds every frame from its pieces and compares it with the sheet.
fn check_sprite(target: Target, packed: &Packed, id: SpriteId, source: &Picture) {
    let image: &SpriteImage = &packed.assets.sprites[usize::from(id.0)];
    let (width, height) = (u32::from(image.width), u32::from(image.height));
    let shape = |frame: usize| -> Vec<_> {
        let pieces = image.frames[frame].iter();
        pieces.map(|p| (p.dx, p.dy, p.w, p.h)).collect()
    };
    for (f, frame) in image.frames.iter().enumerate() {
        assert_eq!(shape(f), shape(0), "every frame has the same pieces");
        let left = f as u32 % (source.width / width) * width;
        let top = f as u32 / (source.width / width) * height;
        let mut drawn = 0;
        for piece in frame {
            for column in 0..u32::from(piece.w) {
                for row in 0..u32::from(piece.h) {
                    let (tiles, tile) = if target == Target::Snes {
                        let tile = u32::from(piece.tile) + column + row * 16;
                        (&packed.assets.sprite_tiles, tile)
                    } else {
                        let tile = u32::from(piece.tile) + column * u32::from(piece.h) + row;
                        (&packed.assets.tiles, tile)
                    };
                    for (p, number) in decode(target, tiles, tile as usize).into_iter().enumerate()
                    {
                        let x = left + u32::from(piece.dx) + column * 8 + p as u32 % 8;
                        let y = top + u32::from(piece.dy) + row * 8 + p as u32 / 8;
                        let pixel = source.pixels[(y * source.width + x) as usize];
                        assert_pixel(target, packed, image.palette.into(), number, pixel);
                    }
                    drawn += 1;
                }
            }
        }
        assert_eq!(drawn, width * height / 64);
    }
}

#[test]
fn tile_sheets_and_sprites_come_back_as_drawn() {
    let tiles = [pattern(48, 24, 0), pattern(16, 16, 5)];
    let sizes = [(8, 8), (16, 16), (24, 40), (40, 8), (64, 64), (56, 24)];
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let mut sets = vec![packer.tiles("a", &tiles[0]).unwrap()];
        let sprites: Vec<_> = sizes
            .iter()
            .zip(0..)
            .map(|(&(w, h), seed)| {
                let source = pattern(w * 2, h * 2, seed);
                (packer.sprite("s", &source, w, h).unwrap(), source)
            })
            .collect();
        // Added after the sprites, yet still numbered before them.
        sets.push(packer.tiles("b", &tiles[1]).unwrap());
        let packed = packer.finish().unwrap();

        for (&id, source) in sets.iter().zip(&tiles) {
            check_tile_set(target, &packed, id, source);
        }
        for (id, source) in &sprites {
            check_sprite(target, &packed, *id, source);
        }
        assert_eq!(packed.assets.tiles[..32], [0; 32]);
        assert_eq!(packed.tile_sets[0].cells[0] & 0x3FF, 1);
        assert_eq!(packed.assets.palette.len(), target.colors());
        assert_eq!(packed.assets.palette[0], 0);
        assert_eq!(
            packed.assets.sprite_tiles.is_empty(),
            target != Target::Snes
        );
    }
}

#[test]
fn identical_frames_share_tiles_and_blank_frames_keep_their_pieces() {
    // Frames: drawn, fully transparent, the first one again.
    let source = picture(96, 40, |x, _| {
        if (32..64).contains(&x) {
            [0; 4]
        } else {
            shade(1 + x % 32 / 8)
        }
    });
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let id = packer.sprite("s", &source, 32, 40).unwrap();
        let packed = packer.finish().unwrap();
        check_sprite(target, &packed, id, &source);
        let frames = &packed.assets.sprites[0].frames;
        assert_eq!(frames[0], frames[2]);
        assert_eq!(frames[1].len(), frames[0].len());
        assert_ne!(frames[1], frames[0]);
    }
}

#[test]
fn snes_blocks_of_many_sprites_never_wrap_a_row() {
    let mut packer = Packer::new(Target::Snes);
    let sources: Vec<_> = (0..6).map(|seed| pattern(24, 24, seed)).collect();
    let ids: Vec<_> = sources
        .iter()
        .map(|s| packer.sprite("s", s, 24, 24).unwrap())
        .collect();
    let packed = packer.finish().unwrap();
    for (&id, source) in ids.iter().zip(&sources) {
        check_sprite(Target::Snes, &packed, id, source);
        let pieces = &packed.assets.sprites[usize::from(id.0)].frames[0];
        assert!(pieces.iter().all(|p| p.w == 1 || p.tile % 16 <= 14));
    }
    // 54 tiles, packed without a gap.
    assert_eq!(packed.assets.sprite_tiles.len(), 54 * 32);
}

#[test]
fn opaque_black_is_a_colour_and_the_output_is_deterministic() {
    let black = picture(8, 8, |x, _| [0, 0, 0, if x < 4 { 255 } else { 0 }]);
    let build = || {
        let mut packer = Packer::new(Target::MegaDrive);
        packer.tiles("black", &black).unwrap();
        packer.tiles("white", &solid(8, 8)).unwrap();
        packer.finish().unwrap()
    };
    let packed = build();
    assert_eq!(packed.assets.tiles[32..36], [0x11, 0x11, 0, 0]);
    // The sheets share no colour, so each starts a palette.
    assert_eq!(packed.assets.palette[1], 0);
    assert_eq!(packed.assets.palette[17], 0x0EEE);
    assert_eq!(packed, build());
}

#[test]
fn alpha_below_half_is_transparent() {
    let edge = picture(8, 8, |x, _| [255, 0, 0, if x % 2 == 0 { 128 } else { 127 }]);
    let mut packer = Packer::new(Target::Pc);
    packer.tiles("edge", &edge).unwrap();
    let packed = packer.finish().unwrap();
    assert_eq!(packed.assets.tiles[32..36], [0x10; 4]);
}
