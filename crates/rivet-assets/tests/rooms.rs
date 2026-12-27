//! Sprites that have video memory for only some of their frames.

mod common;

use common::{picture, shade};
use rivet_assets::{Packed, Packer, Picture};
use rivet_mir::Target;
use rivet_mir::assets::Piece;

/// Five frames of 24x32 pixels, of which the last is as the second.
fn walk() -> Picture {
    picture(24 * 5, 32, |x, y| {
        let frame = [0, 1, 2, 3, 1][(x / 24) as usize];
        let x = x % 24;
        shade((x * 7 + y * 13 + x * y / 3 + frame * 4) % 15)
    })
}

/// Packs the frames with room for `rooms` of them, or for all.
fn pack(target: Target, rooms: Option<u32>) -> Packed {
    let mut packer = Packer::new(target);
    let id = packer.sprite("walk", &walk(), 24, 32).unwrap();
    if let Some(rooms) = rooms {
        packer.stream(id, rooms).unwrap();
    }
    packer.finish().unwrap()
}

/// The numbers in video memory of a piece's tiles, each with its place in a frame.
fn tiles(target: Target, piece: &Piece) -> Vec<(usize, (usize, usize))> {
    let [dx, dy, w, h] = [piece.dx / 8, piece.dy / 8, piece.w, piece.h].map(usize::from);
    let first = usize::from(piece.tile);
    let places = (0..w).flat_map(|x| (0..h).map(move |y| (x, y)));
    let number = |(x, y)| match target {
        Target::Snes => first + x + 16 * y,
        _ => first + x * h + y,
    };
    places
        .map(|at| (number(at), (dx + at.0, dy + at.1)))
        .collect()
}

#[test]
fn the_frames_are_those_that_would_be_loaded() {
    for target in Target::FLAT {
        let (all, some) = (pack(target, None).assets, pack(target, Some(2)).assets);
        assert!(all.streams.is_empty());
        let [stream] = &some.streams[..] else {
            panic!("one image is streamed");
        };
        let room = &some.sprites[0].frames[0];
        assert_eq!(some.sprites[0].frames.len(), 2);
        assert_eq!(stream.frames.len(), 5);
        assert_eq!(stream.frames[4], stream.frames[1], "equal frames are one");
        assert_eq!(some.streamed.len(), 4 * 12 * 32);
        let loaded = match target {
            Target::Snes => &all.sprite_tiles,
            _ => &all.tiles,
        };
        for (frame, &source) in stream.frames.iter().enumerate() {
            // Where a tile of the room comes from.
            let first = usize::from(room[0].tile);
            let sent = |tile: usize| match target {
                Target::Snes => (tile - first) / 16 * 3 + (tile - first) % 16,
                _ => tile - first,
            };
            for (piece, there) in room.iter().zip(&all.sprites[0].frames[frame]) {
                for (tile, wanted) in tiles(target, piece).iter().zip(tiles(target, there)) {
                    assert_eq!(tile.1, wanted.1);
                    let from = usize::from(source) + sent(tile.0);
                    assert_eq!(
                        some.streamed[from * 32..][..32],
                        loaded[wanted.0 * 32..][..32],
                        "frame {frame} at {:?} on {}",
                        tile.1,
                        target.title()
                    );
                }
            }
        }
    }
}

#[test]
fn what_is_packed_is_valid() {
    for target in Target::FLAT {
        for rooms in 1..4 {
            let assets = pack(target, Some(rooms)).assets;
            assert!(assets.has_valid_streams(target, 512), "{}", target.title());
            assert!(!assets.has_valid_streams(target, 12), "{}", target.title());
        }
    }
}

#[test]
fn enough_rooms_for_all_frames_are_no_rooms() {
    for target in Target::FLAT {
        for rooms in [4, 5, u32::MAX] {
            assert!(pack(target, Some(rooms)).assets.streams.is_empty());
        }
    }
}

#[test]
fn stages_with_one_image_each_have_the_rooms_in_one_place() {
    for target in Target::FLAT {
        let mut packer = Packer::new(target);
        let ids = ["walk", "swim"].map(|name| {
            let id = packer.sprite(name, &walk(), 24, 32).unwrap();
            packer.stream(id, 2).unwrap();
            id
        });
        packer.stage("LAND", &[], &ids[..1]).unwrap();
        packer.stage("SEA", &[], &ids[1..]).unwrap();
        let assets = packer.finish().unwrap().assets;
        let stages: Vec<u128> = assets.streams.iter().map(|s| s.stages).collect();
        assert_eq!(stages, [1, 2], "{}", target.title());
        assert_eq!(assets.sprites[0].frames, assets.sprites[1].frames);
        assert!(assets.has_valid_streams(target, 512));
    }
}
