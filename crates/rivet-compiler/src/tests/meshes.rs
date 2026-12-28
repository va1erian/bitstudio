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
fn a_file_is_loaded_once() {
    let source = "let ONE = mesh(\"square.mesh\"); let TWO: mesh = mesh(\"square.mesh\");
        on start { space.draw(TWO, vec(0.0, 0.0, 4.0), 0, 0, 0, color(255, 0, 0)); }";
    let program = compiled(source);
    let space = &program.assets.space;
    assert_eq!((space.meshes.len(), space.textures.len()), (1, 1));
    assert!(space.is_valid());
    // Faces without a texture come first.
    let textures = space.meshes[0].faces.iter().map(|face| face.texture);
    assert_eq!(textures.collect::<Vec<_>>(), [None, Some(0)]);
    assert_eq!(uses(source, HalOp::Mesh), [[0, 0x1F, 0, 0]]);
}

#[test]
fn other_programs_may_have_made_a_mesh() {
    let source = "let SQUARE = mesh(\"square.mesh\"); let BOX = mesh(\"models/box.obj\");
        on start { space.draw(BOX, vec(0.0, 0.0, 4.0), 0, 0, 0, color(255, 255, 255)); }";
    let space = compiled(source).assets.space;
    assert_eq!((space.meshes.len(), space.textures.len()), (2, 1));
    // The same square, which the file that is ours has in front of a green one.
    assert_eq!(space.meshes[0].points, space.meshes[1].points);
    assert_eq!(space.meshes[0].faces[1], space.meshes[1].faces[0]);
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
            "lost.obj",
            "`lost.obj`, line 2: cannot read `gone.mtl`: no such file",
        ),
        (
            "wrong.obj",
            "`wrong.obj`, line 2: `wrong.mtl`, line 2: a colour is written `Kd 1 0.5 0`",
        ),
        (
            "a.map",
            "`a.map`, line 1: `map` is unknown; a line begins with `texture`, `point`, `face` or `smooth`",
        ),
    ] {
        let source = format!(
            "let IT = mesh(\"{file}\"); fn f() {{ space.draw(IT, vec(0.0, 0.0, 0.0), 0, 0, 0, color(0, 0, 0)); }}"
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
        let eye = sight([eye_yaw, eye_pitch, 0]);
        // Before the camera, a little to the side.
        let [x, y, z] = [0, 1, 2].map(|n| eye[0][n] * 3.0 + eye[1][n] * -5.0 + eye[2][n] * 40.0);
        let source = format!(
            "{TOP} on start {{
                camera.at = vec(1.5, 20.0, -3.25);
                camera.yaw = {eye_yaw};
                camera.pitch = {eye_pitch};
                space.draw(SQUARE, camera.at + vec({x:.4}, {y:.4}, {z:.4}), {yaw}, {pitch}, {roll},
                    color(255, 255, 255));
            }}"
        );
        let found = uses(&source, HalOp::Transform).remove(0);
        let wanted = product(eye, turn([yaw, pitch, roll]));
        for (at, wanted) in wanted.as_flattened().iter().enumerate() {
            let off = (f64::from(found[at]) - wanted * 4096.0).abs();
            assert!(off < 4.0, "{at} is {off} off with {yaw} {pitch} {roll}");
        }
        for (wanted, found) in [3.0, -5.0, 40.0].into_iter().zip(&found[9..]) {
            let off = (f64::from(*found) / 65536.0 - wanted).abs();
            // A turn is right to 1/4096, for each of 40 units.
            assert!(off < 0.03, "{off} off with {eye_yaw} {eye_pitch}");
        }
    }
}

#[test]
fn light_stays_in_the_world_when_the_camera_turns() {
    // Down and to the right, before and after the camera looks to the right.
    let source = "on start {
        space.light(vec(5.0, -5.0, 0.0), color(255, 0, 0), color(0, 0, 255));
        camera.yaw = 16384;
        space.draw(SQUARE, vec(4.0, 0.0, 0.0), 0, 0, 0, color(0, 0, 0));
        space.draw(SQUARE, vec(5.0, 0.0, 0.0), 0, 0, 0, color(0, 0, 0));
    }";
    let lights = uses(&format!("{TOP}{source}"), HalOp::Light);
    assert_eq!(lights.len(), 2, "worked out once");
    let half = 2896;
    let first = &lights[0];
    assert!((first[0] + half).abs() <= 1 && (first[1] + half).abs() <= 1 && first[2] == 0);
    assert_eq!(first[3..], [0x1F, 0x7C00]);
    let turned = &lights[1];
    assert!(turned[0].abs() <= 1 && (turned[1] + half).abs() <= 1 && (turned[2] + half).abs() <= 1);
}

#[test]
fn a_lens_is_held_within_its_limits() {
    let source = "on start { space.lens(0); space.lens(300); space.lens(60000); }";
    assert_eq!(uses(source, HalOp::Lens), [[64], [300], [1024]]);
}

#[test]
fn a_camera_looks_at_a_place() {
    let source = format!(
        "{TOP} on start {{ camera.at = vec(3.0, 9.0, -2.0); camera.look(vec(-8.0, 1.5, 20.0));
            space.draw(SQUARE, vec(-8.0, 1.5, 20.0), 0, 0, 0, color(0, 0, 0)); }}"
    );
    let found = uses(&source, HalOp::Transform).remove(0);
    let place: Vec<f64> = found[9..].iter().map(|n| f64::from(*n) / 65536.0).collect();
    let length = (11.0_f64.powi(2) + 7.5_f64.powi(2) + 22.0_f64.powi(2)).sqrt();
    assert!(
        place[0].abs() < 0.05 && place[1].abs() < 0.05 && (place[2] - length).abs() < 0.05,
        "{place:?}"
    );
}

#[test]
fn what_cannot_be_seen_is_not_drawn() {
    // The square reaches 1.42 from its middle, and the picture 0.625 to the side and 0.469
    // up for each unit away.
    for (place, seen) in [
        ("0.0, 0.0, 9.0", true),
        ("0.0, 0.0, -1.3", true),
        ("0.0, 0.0, -1.5", false),
        ("0.0, 0.0, 257.3", true),
        ("0.0, 0.0, 257.5", false),
        ("7.8, 0.0, 9.0", true),
        ("-8.0, 0.0, 9.0", false),
        ("0.0, -6.2, 9.0", true),
        ("0.0, 6.4, 9.0", false),
    ] {
        let source = format!(
            "{TOP} on start {{ space.draw(SQUARE, vec({place}), 0, 0, 0, color(0, 0, 0)); }}"
        );
        assert_eq!(
            uses(&source, HalOp::Mesh).len(),
            usize::from(seen),
            "{place}"
        );
    }
}

#[test]
fn models_are_drawn_where_they_are() {
    let source = format!(
        "{TOP} on start {{ spawn(Pos {{ at: vec(1.0, 2.0, 9.0) }}, Model {{ mesh: SQUARE, behind: 2.5 }});
            spawn(Pos {{ at: vec(0.0, 0.0, 9.0) }}, Turn {{ yaw: 16384 }},
                Model {{ mesh: SQUARE, tint: color(255, 0, 0) }});
            spawn(Pos {{ at: vec(0.0, 0.0, 9.0) }}); }}
        system move {{ for (p: mut Pos) {{ p.at.z += 1.0; }} }}"
    );
    let calls = run(&compiled(&source), 1, &[]).calls;
    let of = |op| calls.iter().filter(move |(found, _)| *found == op);
    let drawn: Vec<_> = of(HalOp::Mesh).map(|(_, args)| &args[1..]).collect();
    assert_eq!(drawn, [[0x1F, 0, 0], [0x7FFF, 10, 0]]);
    let places: Vec<_> = of(HalOp::Transform)
        .map(|(_, a)| [a[0], a[9], a[10], a[11]])
        .collect();
    let one = 65536;
    assert_eq!(
        places,
        [[0, 0, 0, 10 * one], [4096, one, -2 * one, 10 * one]]
    );
}

#[test]
fn a_program_without_meshes_may_have_models() {
    let source = "on start { spawn(Pos { at: vec(0.0, 0.0, 9.0) }, Model { }); }";
    for target in Target::SPACE {
        let calls = run(&try_compile(source, target).expect("it is right"), 2, &[]).calls;
        assert!(calls.iter().all(|(op, _)| *op != HalOp::Mesh));
    }
}

#[test]
fn nothing_is_drawn_behind_the_fog() {
    let drawn = |setup: &str| {
        let source = format!(
            "{TOP}on start {{ {setup}
                 for z in 0..30 {{
                     let at = vec(0.0, 0.0, z as fix * 10.0 + 5.0);
                     space.draw(SQUARE, at, 0, 0, 0, color(9, 9, 9));
                 }}
             }}"
        );
        (uses(&source, HalOp::Mesh).len(), uses(&source, HalOp::Fog))
    };
    assert_eq!(drawn(""), (26, vec![]));
    // The square reaches farther than the edge of the fog where its middle does not.
    let (meshes, fog) = drawn("space.fog(20.0, 75.5);");
    assert_eq!((meshes, fog), (8, vec![vec![20 * 256, 75 * 256 + 128]]));
    assert_eq!(
        drawn("space.fog(30.0, 10.0);").1,
        [[30 * 256, 10 * 256]],
        "the machine makes a wall of it"
    );
    let far = drawn("space.fog(-3.0, 9000.0);");
    assert_eq!(far, (26, vec![vec![0, 0xFFFC]]));
}

#[test]
fn a_mesh_can_have_its_picture_the_other_way_round() {
    // On its first face, which is what a board shows.
    compiled("let SQUARE = mesh(\"mirrored.mesh\");");
}
