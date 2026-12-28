//! Boards: pictures that stand in a scene and face the camera.

use rivet_mir::space::Mix;
use rivet_mir::{HalOp, Program, Target};

use super::{messages, run, try_compile};

/// The picture is 32x8, so this has two rows of four frames. The mesh comes first, to
/// see that nothing counts from 0.
const TOP: &str = "let SQUARE = mesh(\"square.mesh\"); let FIRE = texture(\"a.png\", 8, 4);\n";

fn compiled(source: &str) -> Program {
    let problems = |p| panic!("{p:#?}");
    try_compile(source, Target::Ps1).unwrap_or_else(problems)
}

/// The arguments of the operations that `wanted` names, after some rounds.
fn uses(source: &str, rounds: u32, wanted: &[HalOp]) -> Vec<(HalOp, Vec<i32>)> {
    let calls = run(&compiled(source), rounds, &[]).calls;
    let known = |(op, _): &(HalOp, _)| wanted.contains(op);
    calls.into_iter().filter(known).collect()
}

#[test]
fn each_frame_is_a_mesh_and_the_picture_is_shared() {
    let source = format!("{TOP} let ALL: texture = texture(\"a.png\"); on start {{ log(1); }}");
    let space = compiled(&source).assets.space;
    assert_eq!((space.meshes.len(), space.textures.len()), (10, 1));
    assert!(space.is_valid());
    let corner = |mesh: usize, n: usize| space.meshes[mesh].faces[0].corners[n].place;
    assert_eq!([corner(1, 0), corner(1, 2)], [[0, 0], [7, 3]]);
    assert_eq!([corner(6, 0), corner(6, 2)], [[8, 4], [15, 7]]);
    assert_eq!([corner(9, 0), corner(9, 2)], [[0, 0], [31, 7]]);
}

#[test]
fn boards_face_the_camera_and_begin_again_after_the_last_frame() {
    let source = format!(
        "{TOP} on start {{
            camera.yaw = 16384;
            spawn(Pos {{ at: vec(9.0, -1.0, 0.0) }},
                Board {{ texture: FIRE, frame: 11, size: 2.0, tint: color(255, 0, 0) }});
        }}"
    );
    let found = uses(&source, 1, &[HalOp::Transform, HalOp::Mesh]);
    let [(HalOp::Transform, turn), (HalOp::Mesh, mesh)] = found.as_slice() else {
        panic!("one board: {found:?}")
    };
    assert_eq!(turn[..9], [2048, 0, 0, 0, -2048, 0, 0, 0, 2048]);
    assert_eq!(turn[9..], [0, 65536, 9 * 65536]);
    assert_eq!(*mesh, [1 + 11 % 8, 0x1F, 0, 0]);
}

#[test]
fn light_leaves_boards_alone_and_comes_back_after_them() {
    let source = format!(
        "{TOP} on start {{
            space.light(vec(0.0, -1.0, 0.0), color(255, 0, 0), color(0, 0, 255));
            space.board(FIRE, 0, vec(0.0, 0.0, 9.0), 1.0, color(255, 255, 255));
            space.draw(SQUARE, vec(0.0, 0.0, 9.0), 0, 0, 0, color(255, 255, 255));
        }}"
    );
    let found = uses(&source, 0, &[HalOp::Light, HalOp::Mesh]);
    let (none, sun) = ([0, 0, 0, 0, 0x7FFF], [0, -4096, 0, 0x1F, 0x7C00]);
    let expected = [
        (HalOp::Light, sun.to_vec()),
        (HalOp::Light, none.to_vec()),
        (HalOp::Mesh, vec![1, 0x7FFF, 0, 0]),
        (HalOp::Light, sun.to_vec()),
        (HalOp::Mesh, vec![0, 0x7FFF, 0, 0]),
    ];
    assert_eq!(found, expected);
}

#[test]
fn only_boards_that_can_be_seen_are_drawn() {
    let drawn = |at: &str, size: &str| {
        let source = format!(
            "{TOP} on start {{ space.board(FIRE, 0, vec({at}), {size}, color(1, 2, 3)); }}"
        );
        uses(&source, 0, &[HalOp::Transform])
            .pop()
            .map(|(_, a)| a[0])
    };
    assert_eq!(drawn("0.0, 0.0, 9.0", "1.0"), Some(1024));
    assert_eq!(drawn("0.0, 0.0, -9.0", "1.0"), None);
    // Below the picture, unless it is a high one.
    assert_eq!(drawn("0.0, -12.0, 9.0", "1.0"), None);
    assert_eq!(drawn("0.0, -12.0, 9.0", "12.0"), Some(12 * 1024));
    // There is an end to it.
    assert_eq!(drawn("0.0, 0.0, 9.0", "500.0"), Some(32736));
    assert_eq!(drawn("0.0, 0.0, 9.0", "-1.0"), Some(0));
}

#[test]
fn what_is_no_board_draws_nothing() {
    let source = "on start { spawn(Pos { at: vec(0.0, 0.0, 9.0) }, Board { }); }";
    for source in [
        source.to_owned(),
        format!("let SQUARE = mesh(\"square.mesh\"); {source}"),
    ] {
        assert_eq!(uses(&source, 2, &[HalOp::Mesh]), []);
    }
}

#[test]
fn pictures_that_are_wrong_are_reported() {
    for (value, message) in [
        (
            "texture()",
            "`texture` takes a path, or a path and the width and height of a frame, and behind \
             them perhaps `half` or `add`",
        ),
        (
            "texture(\"a.png\", 8)",
            "a texture is mixed with what is behind it by `half` or `add`",
        ),
        (
            "texture(\"a.png\", 8, 8, most)",
            "a texture is mixed with what is behind it by `half` or `add`",
        ),
        (
            "texture(\"gone.png\", 8, 8)",
            "cannot read `gone.png`: no such file",
        ),
        (
            "texture(\"a.map\")",
            "`a.map`: this is not a readable PNG file (Invalid PNG signature.)",
        ),
        (
            "texture(\"a.png\", 5, 8)",
            "`a.png`: a picture of 32x8 has no frames of 5x8",
        ),
        (
            "texture(\"a.png\", 8, 0)",
            "`a.png`: a picture of 32x8 has no frames of 8x0",
        ),
        (
            "texture(\"a.png\", 70000, 8)",
            "`a.png`: a picture of 32x8 has no frames of 70000x8",
        ),
    ] {
        // Its name is known all the same.
        let source = format!(
            "let IT = {value}; let ONE = texture(\"a.png\");
            fn f() {{ space.board(IT, 0, vec(0.0, 0.0, 0.0), 1.0, color(0, 0, 0)); }}"
        );
        let problems = try_compile(&source, Target::Pc3d).expect_err(value);
        let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
        assert_eq!(found, [message], "{value}");
    }
}

#[test]
fn a_2d_project_has_no_textures_but_may_use_the_name() {
    let found = messages("let IT = texture(\"a.png\");");
    assert_eq!(found, ["a 2D project has no `texture`"]);
    let source = "fn texture(a: i32) -> i32 { a * 2 } on start { log(texture(4)); }";
    let program = try_compile(source, Target::Pc).expect("the name is free");
    assert_eq!(run(&program, 0, &[]).logs, [8]);
}

#[test]
fn pictures_are_the_part_of_the_texture_that_their_frame_is() {
    let source = format!(
        "{TOP} let ALL = texture(\"a.png\"); on start {{
            screen.draw(FIRE, 6, -3, 200, color(255, 0, 0));
            screen.draw(FIRE, 8, 1, 2, color(255, 255, 255));
            screen.draw(ALL, 0, 0, 0, color(255, 255, 255));
        }}"
    );
    let found = uses(&source, 0, &[HalOp::Picture]);
    let args: Vec<_> = found.into_iter().map(|(_, args)| args).collect();
    let white = 0x7FFF;
    // Two rows of four frames, and after the last comes the first.
    let first = vec![0, 16, 4, 8, 4, -3, 200, 0x1F, 0];
    let again = vec![0, 0, 0, 8, 4, 1, 2, white, 0];
    assert_eq!(args, [first, again, vec![0, 0, 0, 32, 8, 0, 0, white, 0]]);
}

#[test]
fn the_frames_of_a_texture_that_moves_follow_each_other() {
    let source = "let IT = mesh(\"water.mesh\"); on start { }";
    let program = try_compile(source, Target::Pc3d).expect("it is right");
    assert!(program.assets.space.is_valid());
    let found = run(&program, 41, &[]).calls;
    let paints = found.into_iter().filter(|(op, _)| *op == HalOp::Paint);
    let frames: Vec<Vec<i32>> = paints.map(|(_, args)| args).collect();
    // Four columns and two rows, of which each lasts for 5 frames.
    let wanted = (1..=frames.len() as i32).map(|n| n / 5 % 8);
    let wanted: Vec<Vec<i32>> = wanted.map(|n| vec![0, n % 4, n / 4]).collect();
    assert!(frames.len() > 40, "{frames:?}");
    assert_eq!(frames, wanted);
    let none = uses("on start { }", 5, &[HalOp::Paint]);
    assert_eq!(none, [], "nothing moves");
}

#[test]
fn a_texture_says_how_it_is_mixed() {
    let source = "let A = texture(\"a.png\", half); let B = texture(\"a.png\", 8, 4, add);
        on start {
            screen.draw(A, 0, 0, 0, color(0, 0, 0));
            screen.draw(B, 1, 0, 0, color(0, 0, 0));
        }";
    let found = uses(source, 0, &[HalOp::Picture]);
    let mixes: Vec<i32> = found.into_iter().map(|(_, args)| args[8]).collect();
    assert_eq!(mixes, [1, 2]);
    let program = try_compile(source, Target::Pc3d).expect("it is right");
    let space = program.assets.space;
    let mixes: Vec<_> = space.meshes.iter().map(|m| m.faces[0].mix).collect();
    assert_eq!(mixes[0], Some(Mix::Half));
    assert!(mixes[1..].iter().all(|mix| *mix == Some(Mix::Add)));
    assert_eq!(space.textures.len(), 1, "it is the same picture");
}

#[test]
fn lamps_do_not_shine_on_boards() {
    let source = format!(
        "{TOP} on start {{
            space.lamp(vec(0.0, 0.0, 4.0), 8.0, color(255, 0, 0));
            space.board(FIRE, 0, vec(0.0, 0.0, 5.0), 1.0, color(255, 255, 255));
            space.draw(SQUARE, vec(0.0, 0.0, 5.0), 0, 0, 0, color(255, 255, 255));
            spawn(Pos {{ at: vec(0.0, 0.0, 6.0) }}, Board {{ texture: FIRE }});
        }}"
    );
    let found = uses(&source, 1, &[HalOp::Lamp, HalOp::Glow, HalOp::Mesh]);
    let ops: Vec<HalOp> = found.into_iter().map(|(op, _)| op).collect();
    use HalOp::{Glow, Mesh};
    assert_eq!(ops, [Mesh, Glow, Mesh, Mesh]);
}

#[test]
fn a_program_has_room_for_1024_frames() {
    let pictures = |count: usize| -> String {
        let one = |n| format!("let P{n} = texture(\"a.png\", 1, 1);\n");
        (0..count).map(one).collect()
    };
    let program = try_compile(&pictures(4), Target::Pc3d).expect("it fits");
    assert_eq!(program.assets.space.meshes.len(), 1024);
    assert!(program.assets.space.is_valid());
    let problems = try_compile(&pictures(5), Target::Pc3d).expect_err("one too many");
    let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    let message = "a program has at most 1024 meshes and frames of textures";
    assert_eq!(found, [message]);
}
