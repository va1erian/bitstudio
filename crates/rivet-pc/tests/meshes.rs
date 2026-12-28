//! Meshes and textures in the file format, and on the screen.

mod common;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::Ty::{I16, U8, U16};
use rivet_mir::assets::{Glyphs, LETTERS};
use rivet_mir::space::{Corner, Face, Mesh, Mix, Moving, PLAIN, Space, Texture};
use rivet_mir::{Expr, HalOp, Program, Stmt, Target};
use rivet_pc::{Image, build};

const RED: u16 = 31;
const GREEN: u16 = 31 << 5;

/// A square of two units before the camera, half red and half green. Meshes have `y` up
/// and the screen has it down.
fn square() -> Program {
    let place = [0, 0, 0x4_0000].map(int);
    let turn = [4096, 0, 0, 0, -4096, 0, 0, 0, 4096].map(|part| c(part, I16));
    let transform: Vec<Expr> = turn.into_iter().chain(place).collect();
    let body = vec![
        Stmt::Hal(None, HalOp::Transform, transform),
        Stmt::Hal(
            None,
            HalOp::Mesh,
            vec![c(0, U16), c(0x7FFF, U16), c(0, U16), c(0, U8)],
        ),
        end_frame(),
    ];
    let mut program = program(vec![func("main", 0, &[], None, vec![forever(body)])]);
    program.target = Target::Pc3d;
    program.assets.space = space();
    program
}

fn space() -> Space {
    let corner = |(point, place): (u16, [u8; 2])| Corner {
        point,
        color: [PLAIN; 3],
        place,
    };
    let corners = [(0, [0, 0]), (1, [7, 0]), (2, [7, 7]), (3, [0, 7])];
    let face = Face {
        corners: corners.map(corner).to_vec(),
        normal: [0, 0, -4096],
        texture: Some(0),
        mix: None,
    };
    let mut palette = vec![0; 16];
    palette[1..3].copy_from_slice(&[RED, GREEN]);
    Space {
        glyphs: Glyphs {
            pictures: vec![0; LETTERS * 32],
            palette: vec![0; 16],
        },
        textures: vec![Texture {
            width: 8,
            height: 8,
            palette,
            pixels: [1, 1, 1, 1, 2, 2, 2, 2].repeat(8),
        }],
        meshes: vec![Mesh {
            points: vec![
                [-256, 256, 0],
                [256, 256, 0],
                [256, -256, 0],
                [-256, -256, 0],
            ],
            faces: vec![face],
            ..Mesh::default()
        }],
        stages: Vec::new(),
        moving: Vec::new(),
        blanks: 1,
    }
}

#[test]
fn a_texture_is_on_its_face() {
    let mut machine = machine(&square());
    step(&mut machine);
    step(&mut machine);
    let picture = machine.picture();
    let pixel = |x: usize, y: usize| &picture[(y * 320 + x) * 4..][..3];
    // Two units at a distance of four are 128 pixels.
    assert_eq!(pixel(94, 120), [0, 0, 0]);
    assert!(pixel(100, 60)[0] > 200 && pixel(100, 60)[1] == 0);
    assert!(pixel(220, 180)[1] > 200 && pixel(220, 180)[0] == 0);
    assert_eq!(pixel(226, 120), [0, 0, 0]);
}

/// A program that lays a part of its only texture over the screen.
fn laid(texture: i32, corner: i32, width: i32) -> Program {
    let part = [c(texture, U16), c(corner, U8), c(0, U8)].into_iter();
    let size = [c(width, U16), c(8, U16)];
    let args = part
        .chain(size)
        .chain([c(0, I16), c(0, I16), c(0x7FFF, U16), c(0, U8)]);
    let body = vec![Stmt::Hal(None, HalOp::Picture, args.collect()), end_frame()];
    let main = func("main", 0, &[], None, vec![forever(body)]);
    Program {
        funcs: vec![main],
        ..square()
    }
}

#[test]
fn only_what_is_on_a_texture_is_laid_over_the_screen() {
    let mut right = machine(&laid(0, 4, 4));
    step(&mut right);
    step(&mut right);
    assert!(right.picture()[1] > 200, "its right half is green");
    for (texture, corner, width) in [(1, 0, 8), (0, 1, 8), (0, 0, 0), (0, 8, 1)] {
        let mut machine = machine(&laid(texture, corner, width));
        let problem = machine.step([Pad(0); 2]).expect_err("it stops");
        assert!(problem.to_string().contains("texture"), "{problem}");
    }
}

/// The square with a texture that moves: the halves of the picture are its two frames, and
/// this one is put on it in each round.
fn painted(moving: i32, column: i32, row: i32) -> Program {
    let mut program = square();
    let space = &mut program.assets.space;
    space.textures.push(space.textures[0].part([0, 0], [4, 8]));
    space.moving.push(Moving {
        texture: 1,
        frames: 0,
        pace: 9,
    });
    let face = &mut space.meshes[0].faces[0];
    face.texture = Some(1);
    face.mix = Some(Mix::Half);
    for corner in &mut face.corners {
        corner.place[0] = corner.place[0].min(3);
    }
    let Stmt::Loop { body, .. } = &mut program.funcs[0].body[0] else {
        panic!("the program is a loop");
    };
    let args = [moving, column, row].map(|arg| c(arg, U16)).to_vec();
    body.insert(0, Stmt::Hal(None, HalOp::Paint, args));
    program
}

#[test]
fn a_frame_is_seen_once_all_before_it_is_drawn() {
    let mut machine = machine(&painted(0, 1, 0));
    let mut seen = Vec::new();
    for _ in 0..4 {
        step(&mut machine);
        let pixel = &machine.picture()[(60 * 320 + 100) * 4..][..2];
        seen.push([pixel[0] > 100, pixel[1] > 100]);
    }
    seen.dedup();
    // Red is the first frame, and green the one that was put there.
    let shown = seen.iter().filter(|colors| **colors != [false; 2]);
    assert_eq!(shown.collect::<Vec<_>>(), [&[true, false], &[false, true]]);
    for (moving, column, row) in [(1, 0, 0), (0, 2, 0), (0, 0, 1)] {
        let problem = failure(&painted(moving, column, row));
        assert!(problem.contains("has no frame"), "{problem}");
    }
}

#[test]
fn meshes_round_trip() {
    for program in [staged(), painted(0, 0, 0)] {
        let image = build(&program).expect("builds");
        let bytes = image.to_bytes();
        assert_eq!(Image::from_bytes(&bytes).expect("loads"), image);
        for len in 0..bytes.len() {
            assert!(Image::from_bytes(&bytes[..len]).is_err(), "cut at {len}");
        }
    }
}

#[test]
fn what_is_not_there_is_rejected() {
    let moves = |space: &mut Space, texture| {
        space.moving.push(Moving {
            texture,
            frames: 0,
            pace: 1,
        });
    };
    let broken: [&dyn Fn(&mut Space); 10] = [
        &|space| space.stages = vec![vec![1]],
        &|space| space.meshes[0].faces[0].corners[1].point = 4,
        &|space| space.meshes[0].faces[0].corners[1].place = [8, 0],
        &|space| space.meshes[0].faces[0].corners.truncate(2),
        &|space| space.meshes[0].faces[0].texture = Some(1),
        &|space| space.textures[0].pixels[9] = 16,
        &|space| space.textures[0].width = 9,
        &|space| space.blanks = 2,
        &|space| moves(space, 1),
        &|space| (0..17).for_each(|_| moves(space, 0)),
    ];
    for change in broken {
        let mut program = square();
        change(&mut program.assets.space);
        assert!(build(&program).is_err());
    }
}

/// The square and its picture in a corner, both only in the second stage, which is there
/// after the third picture.
fn staged() -> Program {
    let mut program = square();
    let frame = |op: Stmt| {
        let Stmt::Loop { body, .. } = &square().funcs[0].body[0] else {
            panic!("the program is a loop");
        };
        let Stmt::Loop { body: picture, .. } = &laid(0, 0, 8).funcs[0].body[0] else {
            panic!("the program is a loop");
        };
        let mut all = vec![op];
        all.extend_from_slice(&body[..2]);
        all.extend_from_slice(picture);
        all
    };
    let stage = |number| Stmt::Hal(None, HalOp::Stage, vec![c(number, U8)]);
    let nothing = || Stmt::Hal(None, HalOp::Log, vec![int(0)]);
    let mut body = [frame(nothing()), frame(nothing()), frame(stage(1))].concat();
    body.push(forever(frame(nothing())));
    program.funcs[0].body = body;
    program.assets.space.stages = vec![vec![], vec![0]];
    program
}

#[test]
fn only_what_the_stage_has_is_shown() {
    let mut machine = machine(&staged());
    let mut shown = Vec::new();
    for _ in 0..5 {
        step(&mut machine);
        let pixel = |x: usize, y: usize| machine.picture()[(y * 320 + x) * 4];
        shown.push([pixel(0, 0) > 200, pixel(100, 60) > 200]);
    }
    let (nothing, both) = ([false; 2], [true; 2]);
    assert_eq!(shown[..2], [nothing; 2]);
    assert_eq!(shown[3..], [both; 2]);
}

/// The square in the dark but for what these operations make of it.
fn lit(ops: Vec<(HalOp, Vec<Expr>)>) -> Program {
    let dark = [c(0, I16), c(0, I16), c(0, I16), c(0, U16), c(0, U16)];
    let mut program = square();
    let Stmt::Loop { body, .. } = &mut program.funcs[0].body[0] else {
        panic!("the program is a loop");
    };
    let light = (HalOp::Light, dark.to_vec());
    let ops = [light].into_iter().chain(ops);
    let ops = ops.map(|(op, args)| Stmt::Hal(None, op, args));
    body.splice(1..1, ops);
    program
}

/// A lamp at the left upper corner of the square, which reaches as far as it is wide.
fn lamp() -> (HalOp, Vec<Expr>) {
    let place = [-64, 64, 0].map(|part| c(part, I16)).into_iter();
    let args = place.chain([c(128, U16), c(0x7FFF, U16)]);
    (HalOp::Lamp, args.collect())
}

fn glow(color: i32) -> (HalOp, Vec<Expr>) {
    let from = [0, 0, -4096].map(|part| c(part, I16)).into_iter();
    (HalOp::Glow, from.chain([c(color, U16)]).collect())
}

#[test]
fn lamps_light_what_is_near_them() {
    let shown = |ops| {
        let mut machine = machine(&lit(ops));
        step(&mut machine);
        step(&mut machine);
        let pixel = |x: usize, y: usize| machine.picture()[(y * 320 + x) * 4..][..3].to_vec();
        [pixel(100, 60), pixel(100, 170), pixel(220, 180)]
    };
    assert_eq!(shown(vec![]), [[0; 3]; 3]);
    let [near, below, far] = shown(vec![lamp()]);
    assert!(near[0] > 200 && below[0] < 60 && far[1] == 0);
    let [near, below, far] = shown(vec![glow(0x03E0)]);
    assert!(near[0] == 0 && below[0] == 0 && far[1] > 200);
    // The fifth is one too many, and would light the other corner.
    let mut lamps = vec![lamp(); 5];
    lamps[4].1[..2].clone_from_slice(&[c(64, I16), c(-64, I16)]);
    assert_eq!(shown(lamps)[2], [0; 3]);
}

#[test]
fn damaged_meshes_never_panic() {
    let bright = lit(vec![lamp(), lamp(), lamp(), lamp(), glow(0x7FFF)]);
    let seeds = [square(), laid(0, 0, 8), bright, staged(), painted(0, 1, 0)];
    let seeds = seeds.map(|program| build(&program).expect("builds").to_bytes());
    let accepted = run_mutants(&seeds, 5_000);
    assert!(accepted > 500, "only {accepted} mutants were run");
}
