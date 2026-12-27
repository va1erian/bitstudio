//! Sprites whose frames are sent when they are drawn: what a whole game does not show.

mod common;

#[path = "common/assets.rs"]
mod assets;

#[path = "common/console.rs"]
mod console;

#[path = "common/program.rs"]
mod program;

use console::Console;
use program::*;
use rivet_emu::Snes;
use rivet_mir::assets::Stream;
use rivet_mir::{BinOp, HalOp, LocalId, Program, Stmt, Ty};
use rivet_w65816::{BuildError, build};

/// The first four tiles of the sheet.
const COLORS: [&str; 4] = ["red", "green", "blue", "white"];

/// Shows two of four frames, each of one colour, in two rooms. Every picture has others.
fn program() -> Program {
    let frame = |add| {
        let sum = bin(BinOp::Add, Ty::U8, local(0), c(add, Ty::U8));
        bin(BinOp::And, Ty::U8, sum, c(3, Ty::U8))
    };
    let draw = |add, x| {
        let (byte, word) = (|v| c(v, Ty::U8), |v| c(v, Ty::I16));
        let args = vec![byte(1), frame(add), word(x), word(0), byte(0)];
        Stmt::Hal(None, HalOp::Sprite, args)
    };
    let forever = Stmt::Loop {
        cond: None,
        body: vec![
            draw(0, 0),
            draw(1, 16),
            Stmt::SetLocal(LocalId(0), frame(1)),
            assets::end_frame(),
        ],
        step: vec![],
    };
    let mut program = program::program(vec![], vec![], vec![entry(vec![Ty::U8], vec![forever])]);
    program.assets = assets::assets();
    let assets = &mut program.assets;
    let tiles = [0, 1, 16, 17].map(|tile| &assets.sprite_tiles[tile * 32..][..32]);
    assets.streamed = tiles.concat();
    assets.streams = vec![Stream {
        image: 1,
        name: "BALL".into(),
        frames: vec![0, 1, 2, 3],
        stages: 1,
    }];
    let image = &mut assets.sprites[1];
    let room = |tile| {
        let mut room = image.frames[0].clone();
        room[0].tile = tile;
        room
    };
    image.frames = vec![room(40), room(300)];
    program
}

/// The colours of the two sprites in 40 pictures after the first with any.
fn pictures(rom: Vec<u8>) -> Vec<[&'static str; 2]> {
    let mut console = Console(Snes::new(rom).expect("the ROM loads"));
    let backdrop = {
        console.run(1);
        console.color(100, 100)
    };
    let pictures = std::iter::repeat_with(|| {
        console.run(1);
        [console.color(4, 4), console.color(20, 4)]
    });
    let shown = pictures.take(100).skip_while(|p| p[0] == backdrop);
    shown.take(40).collect()
}

fn expected() -> Vec<[&'static str; 2]> {
    let one = |i: usize| [COLORS[i % 4], COLORS[(i + 1) % 4]];
    (0..40).map(one).collect()
}

#[test]
fn the_count_of_frames_may_begin_again() {
    let rom = build(&program()).unwrap();
    assert_eq!(pictures(rom.bytes.clone()), expected());
    // The same with a count that ends soon: `lda #2`, `sta.w STREAM_NOW`.
    let mut bytes = rom.bytes;
    let start = bytes
        .windows(6)
        .position(|b| b == [0xA9, 2, 0, 0x8D, 0x7C, 0x23]);
    let start = start.expect("it counts from 2");
    bytes[start + 1..start + 3].copy_from_slice(&0xFFF0_u16.to_le_bytes());
    assert_eq!(pictures(bytes), expected());
}

#[test]
fn what_is_not_there_is_refused() {
    let refused = |change: fn(&mut Program)| {
        let mut program = program();
        change(&mut program);
        matches!(build(&program), Err(BuildError::Invalid(_)))
    };
    assert!(!refused(|_| ()));
    assert!(refused(|p| p.assets.streams[0].image = 9), "no such image");
    assert!(
        refused(|p| p.assets.streams[0].frames[3] = 4),
        "no such tiles"
    );
    assert!(refused(|p| p.assets.streams[0].frames.clear()), "no frames");
    assert!(refused(|p| p.assets.sprites[1].frames.clear()), "no rooms");
    assert!(
        refused(|p| p.assets.sprites[1].frames[1][0].tile = 512),
        "a room past the tiles of sprites"
    );
}
