//! Sprites with rooms for only some of their frames: the PC says what consoles cannot
//! show.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::assets::{PC_TILES, Piece, SpriteImage, Stream};
use rivet_mir::{HalOp, Program, Stmt, Target};
use rivet_pc::Image;

/// An image of 8x8 pixels with two rooms, whose three frames are of one colour each.
fn program(body: Vec<Stmt>) -> Program {
    let mut program = once(&[], body);
    let assets = &mut program.assets;
    assets.palette = vec![0; 64];
    for (number, rgb) in [[255, 0, 0], [0, 255, 0], [0, 0, 255]]
        .into_iter()
        .enumerate()
    {
        assets.palette[1 + number] = Target::Pc.color(rgb);
    }
    assets.tiles = vec![0; 32];
    assets.streamed = [0x11, 0x22, 0x33].map(|byte| [byte; 32]).concat();
    let room = |tile| {
        vec![Piece {
            dx: 0,
            dy: 0,
            w: 1,
            h: 1,
            tile,
        }]
    };
    assets.sprites = vec![SpriteImage {
        width: 8,
        height: 8,
        palette: 0,
        frames: vec![room(30), room(31)],
    }];
    assets.streams = vec![Stream {
        image: 0,
        name: "BALL".into(),
        frames: vec![0, 1, 2],
        stages: 1,
    }];
    program
}

fn draw(frame: i32, x: i32) -> Stmt {
    hal(HalOp::Sprite, &[0, frame, x, 0, 0])
}

#[test]
fn a_frame_has_one_room_however_often_it_is_drawn() {
    let body = vec![
        draw(2, 0),
        draw(1, 8),
        draw(2, 16),
        draw(0, 400),
        draw(0, -8),
    ];
    let mut vm = machine(&program(body));
    step(&mut vm);
    let shown = [4, 12, 20].map(|x| {
        let p = &vm.picture()[x * 4..][..3];
        [p[0], p[1], p[2]]
    });
    assert_eq!(shown, [[0, 0, 255], [0, 255, 0], [0, 0, 255]]);
}

#[test]
fn more_frames_than_rooms_stop_the_program() {
    let why = failure(&program(vec![draw(0, 0), draw(1, 8), draw(2, 16)]));
    assert!(
        why.contains("has room for 2 different frames at once"),
        "{why}"
    );
    let why = failure(&program(vec![draw(3, 0)]));
    assert!(why.contains("has no frame 3"), "{why}");
}

#[test]
fn a_file_keeps_the_rooms_and_a_wrong_one_is_refused() {
    let image = rivet_pc::build(&program(vec![draw(0, 0)])).unwrap();
    let bytes = image.to_bytes();
    let read = Image::from_bytes(&bytes).unwrap();
    assert_eq!(read.to_bytes(), bytes);
    for change in [
        (|p| p.assets.streams[0].image = 1) as fn(&mut Program),
        |p| p.assets.streams[0].frames[2] = 3,
        |p| p.assets.streams[0].frames.clear(),
        |p| p.assets.sprites[0].frames[0][0].tile = PC_TILES as u16,
        |p| p.assets.sprites[0].frames[0].clear(),
    ] {
        let mut wrong = program(vec![draw(0, 0)]);
        change(&mut wrong);
        let refused = match rivet_pc::build(&wrong) {
            Ok(image) => Image::from_bytes(&image.to_bytes()).is_err(),
            Err(_) => true,
        };
        assert!(refused);
    }
}
