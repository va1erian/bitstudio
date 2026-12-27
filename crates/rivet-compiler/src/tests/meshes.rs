//! Meshes: how they are loaded, and where the prelude puts them.

use std::f64::consts::TAU;

use rivet_mir::{HalOp, Program, Target};

use super::{messages, run, try_compile};

const TOP: &str = "let SQUARE = mesh(\"square.mesh\");\n";

fn compiled(source: &str) -> Program {
    let problems = |p| panic!("{p:#?}");
    try_compile(source, Target::Ps1).unwrap_or_else(problems)
}

/// The arguments of every use of an operation, in the first frame.
fn uses(source: &str, op: HalOp) -> Vec<Vec<i32>> {
    let calls = run(&compiled(source), 0, &[]).calls;
    let wanted = calls.into_iter().filter(|(found, _)| *found == op);
    wanted.map(|(_, args)| args).collect()
}

type Turn = [[f64; 3]; 3];

fn product(a: Turn, b: Turn) -> Turn {
    [0, 1, 2]
        .map(|row| [0, 1, 2].map(|column| (0..3).map(|n| a[row][n] * b[n][column]).sum::<f64>()))
}

/// The turn by three angles in 65536ths: rolled, then pitched, then yawed.
fn turn([yaw, pitch, roll]: [u16; 3]) -> Turn {
    let [y, p, r] = [yaw, pitch, roll].map(|angle| f64::from(angle) / 65536.0 * TAU);
    let yaw = [
        [y.cos(), 0.0, y.sin()],
        [0.0, 1.0, 0.0],
        [-y.sin(), 0.0, y.cos()],
    ];
    let pitch = [
        [1.0, 0.0, 0.0],
        [0.0, p.cos(), -p.sin()],
        [0.0, p.sin(), p.cos()],
    ];
    let roll = [
        [r.cos(), -r.sin(), 0.0],
        [r.sin(), r.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ];
    product(yaw, product(pitch, roll))
}

/// What a camera with these angles makes of a direction: right, down and away.
fn sight(angles: [u16; 3]) -> Turn {
    let turn = turn(angles);
    [0, 1, 2].map(|row| {
        [0, 1, 2].map(|n| {
            if row == 1 {
                -turn[n][row]
            } else {
                turn[n][row]
            }
        })
    })
}

#[test]
fn meshes_share_their_pictures() {
    let source = "let ONE = mesh(\"square.mesh\"); let TWO: mesh = mesh(\"square.mesh\");
        on start { space.draw(TWO, 0.0, 0.0, 4.0, 0, 0, 0, color(255, 0, 0)); }";
    let program = compiled(source);
    let space = &program.assets.space;
    assert_eq!((space.meshes.len(), space.textures.len()), (2, 1));
    assert!(space.is_valid());
    // Faces without a texture come first.
    let textures = space.meshes[0].faces.iter().map(|face| face.texture);
    assert_eq!(textures.collect::<Vec<_>>(), [None, Some(0)]);
    assert_eq!(uses(source, HalOp::Mesh), [[1, 0x1F]]);
}

#[test]
fn files_with_mistakes_are_reported() {
    for (file, message) in [
        ("gone.mesh", "cannot read `gone.mesh`: no such file"),
        (
            "line.mesh",
            "`line.mesh`, line 2: two corners of the face are the same point",
        ),
        (
            "lost.mesh",
            "`lost.mesh`, line 2: cannot read `gone.png`: no such file",
        ),
        (
            "a.map",
            "`a.map`, line 1: `map` is unknown; a line begins with `texture`, `point` or `face`",
        ),
    ] {
        let source = format!(
            "let IT = mesh(\"{file}\"); fn f() {{ space.draw(IT, 0.0, 0.0, 0.0, 0, 0, 0, color(0, 0, 0)); }}"
        );
        let problems = try_compile(&source, Target::Pc3d).expect_err(file);
        let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
        assert_eq!(found, [message]);
    }
}

#[test]
fn a_mesh_is_only_declared() {
    let source = "fn f() { let a = mesh(\"square.mesh\"); }";
    let problems = try_compile(source, Target::Ps1).expect_err("not here");
    assert!(
        problems[0].message.contains("declares an asset"),
        "{problems:?}"
    );
}

#[test]
fn a_2d_project_has_no_meshes_but_may_use_their_names() {
    assert_eq!(messages(TOP), ["a 2D project has no `mesh`"]);
    let found = messages("fn f() { space.lens(9); }");
    assert_eq!(found, ["a 2D project has no `space`"]);
    let source = "struct Net { mesh: u8 = 1 } let space: u8 = 3; fn mesh(a: u8) -> u8 { a + space }
        on start { spawn(Net { }); log(mesh(4) as i32); }";
    let program = try_compile(source, Target::Pc).expect("the names are free");
    assert_eq!(run(&program, 0, &[]).logs, [7]);
}

#[test]
fn a_mesh_is_seen_from_the_camera() {
    let angles = [0_u16, 1, 5000, 16384, 20000, 32768, 41000, 49152, 65535];
    for (n, yaw) in angles.into_iter().enumerate() {
        let (pitch, roll) = (angles[(n * 2 + 1) % 9], angles[(n * 4 + 2) % 9]);
        let (eye_yaw, eye_pitch) = (angles[(n * 5 + 3) % 9], angles[(n * 7 + 4) % 9]);
        let source = format!(
            "{TOP} on start {{
                space.camera(1.5, 20.0, -3.25, {eye_yaw}, {eye_pitch});
                space.draw(SQUARE, 10.0, -4.0, 30.5, {yaw}, {pitch}, {roll}, color(255, 255, 255));
            }}"
        );
        let found = uses(&source, HalOp::Transform).remove(0);
        let eye = sight([eye_yaw, eye_pitch, 0]);
        let wanted = product(eye, turn([yaw, pitch, roll]));
        for (at, wanted) in wanted.as_flattened().iter().enumerate() {
            let off = (f64::from(found[at]) - wanted * 4096.0).abs();
            assert!(off < 4.0, "{at} is {off} off with {yaw} {pitch} {roll}");
        }
        for (row, found) in eye.iter().zip(&found[9..]) {
            let wanted = row[0] * 8.5 + row[1] * -24.0 + row[2] * 33.75;
            let off = (f64::from(*found) / 65536.0 - wanted).abs();
            assert!(off < 0.02, "{off} off with {eye_yaw} {eye_pitch}");
        }
    }
}

#[test]
fn light_stays_in_the_world_when_the_camera_turns() {
    // Down and to the right, before and after the camera looks to the right.
    let source = "on start {
        space.light(16384, 8192, color(255, 0, 0), color(0, 0, 255));
        space.camera(0.0, 0.0, 0.0, 16384, 0);
    }";
    let lights = uses(source, HalOp::Light);
    let half = 2896;
    assert_eq!(lights[0], [-half, -half, 0, 0x1F, 0x7C00]);
    let turned = &lights[1];
    assert!(turned[0].abs() <= 1 && (turned[1] + half).abs() <= 1 && (turned[2] + half).abs() <= 1);
}

#[test]
fn a_lens_is_held_within_its_limits() {
    let source = "on start { space.lens(0); space.lens(300); space.lens(60000); }";
    assert_eq!(uses(source, HalOp::Lens), [[1], [300], [1024]]);
}
