//! Meshes and textures in the file format, and on the screen.

mod common;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::Ty::{I16, U8, U16};
use rivet_mir::assets::{Glyphs, LETTERS};
use rivet_mir::space::{Corner, Face, Mesh, PLAIN, Space, Texture};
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
        }],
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
        .chain([c(0, I16), c(0, I16), c(0x7FFF, U16)]);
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

#[test]
fn meshes_round_trip() {
    let image = build(&square()).expect("builds");
    let bytes = image.to_bytes();
    assert_eq!(Image::from_bytes(&bytes).expect("loads"), image);
    for len in 0..bytes.len() {
        assert!(Image::from_bytes(&bytes[..len]).is_err(), "cut at {len}");
    }
}

#[test]
fn what_is_not_there_is_rejected() {
    let broken: [fn(&mut Space); 7] = [
        |space| space.meshes[0].faces[0].corners[1].point = 4,
        |space| space.meshes[0].faces[0].corners[1].place = [8, 0],
        |space| space.meshes[0].faces[0].corners.truncate(2),
        |space| space.meshes[0].faces[0].texture = Some(1),
        |space| space.textures[0].pixels[9] = 16,
        |space| space.textures[0].width = 9,
        |space| space.blanks = 2,
    ];
    for change in broken {
        let mut program = square();
        change(&mut program.assets.space);
        assert!(build(&program).is_err());
    }
}

#[test]
fn damaged_meshes_never_panic() {
    let seeds = [square(), laid(0, 0, 8)];
    let seeds = seeds.map(|program| build(&program).expect("builds").to_bytes());
    let accepted = run_mutants(&seeds, 5_000);
    assert!(accepted > 500, "only {accepted} mutants were run");
}
