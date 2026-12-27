//! Sprites whose frames are sent when they are drawn: what a whole game does not show.

mod console;

use console::*;
use rivet_emu::MegaDrive;
use rivet_m68k::{BuildError, Rom, build};
use rivet_machine::{Machine, Pad};
use rivet_mir::assets::Stream;
use rivet_mir::footprint::Memory;
use rivet_mir::{BinOp, HalOp, LocalId, Program, Stmt, Ty};

const COLORS: [[u8; 3]; 4] = [RED, GREEN, BLUE, WHITE];

/// Shows two of four frames, each of one colour, in two rooms. Every picture has others.
fn program() -> Program {
    let frame = |add| {
        let sum = binary(BinOp::Add, Ty::U8, local(0), u8c(add));
        binary(BinOp::And, Ty::U8, sum, u8c(3))
    };
    let draw = |add, x| {
        let args = vec![u8c(0), frame(add), i16c(x), i16c(0), u8c(0)];
        hal(HalOp::Sprite, args)
    };
    let body = vec![
        draw(0, 0),
        draw(1, 16),
        Stmt::SetLocal(LocalId(0), frame(1)),
        end_frame(),
    ];
    let mut program = console::program(vec![Ty::U8], Vec::new(), vec![forever(body)]);
    let assets = &mut program.assets;
    assets.streamed = assets.tiles[32..5 * 32].to_vec();
    assets.streams = vec![Stream {
        image: 0,
        name: "BALL".into(),
        frames: vec![0, 1, 2, 3],
        stages: 1,
    }];
    let rooms = assets.sprites[0].frames.iter_mut().flatten();
    rooms
        .zip([20, 21])
        .for_each(|(piece, tile)| piece.tile = tile);
    program
}

/// The colours of the two sprites in `count` pictures after the first with any.
fn pictures(rom: Rom, count: usize) -> Vec<[[u8; 3]; 2]> {
    let mut machine = MegaDrive::new(rom.bytes).expect("the ROM loads");
    let pictures = std::iter::repeat_with(|| {
        machine.step([Pad(0); 2]).expect("it runs");
        let pixel = |x: usize| {
            let p = &machine.picture()[4 * (4 * 320 + x)..][..3];
            [p[0], p[1], p[2]]
        };
        [pixel(4), pixel(20)]
    });
    let shown = pictures.take(60 + count).skip_while(|p| p[0] == BLACK);
    shown.take(count).collect()
}

fn expected(count: usize) -> Vec<[[u8; 3]; 2]> {
    let one = |i: usize| [COLORS[i % 4], COLORS[(i + 1) % 4]];
    (0..count).map(one).collect()
}

#[test]
fn the_count_of_frames_may_begin_again() {
    assert_eq!(pictures(build(&program()).unwrap(), 40), expected(40));
    // The same with a count that ends soon: `move.w #2,(rt_stream_now).w`.
    let mut rom = build(&program()).unwrap();
    let start = rom.symbols["streams_init"] as usize + 2;
    assert_eq!(rom.bytes[start..start + 2], [0, 2]);
    rom.bytes[start..start + 2].copy_from_slice(&0xFFF0_u16.to_be_bytes());
    assert_eq!(pictures(rom, 40), expected(40));
}

#[test]
fn no_frame_lies_across_a_bank() {
    let mut program = program();
    // 250 frames of 64x32 pixels are 256000 bytes.
    let assets = &mut program.assets;
    let image = &mut assets.sprites[0];
    (image.width, image.height) = (64, 32);
    image.frames = vec![Vec::new()];
    for part in 0..2 {
        image.frames[0].push(rivet_mir::assets::Piece {
            dx: 32 * part,
            dy: 0,
            w: 4,
            h: 4,
            tile: 20 + 16 * u16::from(part),
        });
    }
    let number = |at: usize| (at / 1024) as u8;
    assets.streamed = (0..250 * 1024).map(number).collect();
    assets.streams[0].frames = (0..250).map(|frame| 32 * frame).collect();
    let rom = build(&program).unwrap();
    let record = rom.symbols["stream0"] as usize;
    for frame in 0..250 {
        let source = rom.bytes[record + 30 + 4 * frame..][..4]
            .try_into()
            .unwrap();
        let source = u32::from_be_bytes(source) as usize;
        assert_eq!(source >> 17, (source + 1023) >> 17, "frame {frame}");
        assert_eq!(rom.bytes[source..][..1024], [frame as u8; 1024]);
    }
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
    assert!(refused(|p| p.assets.sprites[0].frames.clear()), "no rooms");
    assert!(
        refused(|p| p.assets.sprites[0].frames[1][0].tile = 1536),
        "a room among the cells of a playfield"
    );
    assert!(
        refused(|p| {
            let twice = p.assets.streams[0].clone();
            p.assets.streams.push(twice);
        }),
        "an image that is there twice"
    );
}

#[test]
fn others_pay_nothing_for_it() {
    let mut without = program();
    without.assets = assets();
    let without = build(&without).unwrap();
    let with = build(&program()).unwrap();
    assert!(!without.symbols.contains_key("streams_init"));
    let part = |rom: &Rom| {
        let ram = rom.footprint.area(Memory::WorkRam).unwrap();
        let part = ram.parts.iter().find(|p| p.name == "Frames of sprites");
        part.map(|part| part.bytes)
    };
    assert_eq!(part(&without), None);
    assert_eq!(part(&with), Some(2 * 16));
}
