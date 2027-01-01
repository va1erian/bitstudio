//! Levels of 3D projects: what is drawn, placed and touched in them.

use rivet_mir::{HalOp, Program, Target};
use rivet_syntax::{Diagnostic, Site};

use super::{Recorder, options, run};
use crate::{Files, Source, compile};

/// A room that is 16 units wide, 12 long and 4 high.
const ROOM: &str = "point a -8 0 6\npoint b 8 0 6\npoint c 8 0 -6\npoint d -8 0 -6
point e -8 4 6\npoint f 8 4 6\npoint g 8 4 -6\npoint h -8 4 -6
face a b c d\nface e f b a\nface f g c b\nface g h d c\nface h e a d
";

/// A cube of 2 units that stands on its place. Nobody sees its bottom.
const CRATE: &str = "point a -1 0 1\npoint b 1 0 1\npoint c 1 0 -1\npoint d -1 0 -1
point e -1 2 1\npoint f 1 2 1\npoint g 1 2 -1\npoint h -1 2 -1
face e f g h\nface f e a b\nface g f b c\nface h g c d\nface e h d a
";

/// From 0 to 2 units along 4 units of `z`.
const RAMP: &str = "point a -1 2 2\npoint b 1 2 2\npoint c 1 0 -2\npoint d -1 0 -2\nface a b c d\n";

/// What is in a level's file above its things.
pub(super) const HALL: &str = "mesh room room.mesh\nmesh crate crate.mesh\nmesh ramp ramp.mesh\n";

pub(super) struct Project<'a>(pub &'a str);

impl Files for Project<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let text = match path {
            "room.mesh" => ROOM,
            "crate.mesh" => CRATE,
            "ramp.mesh" => RAMP,
            "wide.mesh" => "point a 0 0 0\npoint b 0 0 9\npoint c 12 0 0\nface a b c",
            // As many faces as a mesh can have.
            "many.mesh" => {
                let points = "point a 0 0 0\npoint b 0 0 9\npoint c 12 0 0\n".to_owned();
                return Ok((points + &"face a b c\n".repeat(2048)).into());
            }
            "bad.mesh" => "\npoint a 0",
            "l.level" => self.0,
            "empty.level" => "backdrop #ff0000",
            _ => return Err("no such file".into()),
        };
        Ok(text.into())
    }
}

pub(super) fn try_compile(level: &str, source: &str) -> Result<Program, Vec<Diagnostic>> {
    let source = format!("let L = level(\"l.level\");\n{source}");
    let name = "main.rv".into();
    let sources = [Source { name, text: source }];
    compile(&sources, &Project(level), &options(Target::Ps1))
}

pub(super) fn ran(level: &str, source: &str, frames: u32) -> Recorder {
    let program = try_compile(level, source).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!(program.assets.space.is_valid());
    run(&program, frames, &[])
}

/// What is logged at the start, once the level is open.
pub(super) fn logs(level: &str, declarations: &str, body: &str) -> Vec<i32> {
    let source = format!("{declarations}\non start {{ space.open(L); {body} }}");
    ran(level, &source, 0).logs
}

/// The problems, after the file and line of those that are not in the source.
pub(super) fn problems(level: &str, source: &str) -> Vec<String> {
    let problems = try_compile(level, source).expect_err("it has a problem");
    let told = |problem: Diagnostic| match problem.at {
        Site::File(at) => format!("{}:{}: {}", at.path, at.line, problem.message),
        Site::Source(_) => problem.message,
    };
    problems.into_iter().map(told).collect()
}

pub(super) fn calls(recorder: &Recorder, op: HalOp) -> Vec<&[i32]> {
    let calls = recorder.calls.iter().filter(|(found, _)| *found == op);
    calls.map(|(_, args)| args.as_slice()).collect()
}

#[test]
fn a_level_is_drawn_as_its_file_says() {
    let level = format!(
        "{HALL}light 0 -2 0 #ff0000 #0000ff\nfog 5 20.5\nbackdrop #00ff00
put crate 0 0 5 behind=1.5\nput crate 300 0 5\nput ramp 0 0 5 hidden\nput room 0 -1 0.125 yaw=16384 tint=#ff0000"
    );
    let recorder = ran(&level, "on start { space.open(L); }", 1);
    assert_eq!(calls(&recorder, HalOp::Backdrop), [[0x3E0]]);
    assert_eq!(calls(&recorder, HalOp::Fog), [[1280, 5248]]);
    let light = calls(&recorder, HalOp::Light);
    // It comes from above, which is where the picture has the lesser numbers.
    assert_eq!(light[0], [0, -4096, 0, 0x1F, 0x7C00]);
    // The second crate is not in the picture.
    assert_eq!(
        calls(&recorder, HalOp::Mesh),
        [[1, 0x7FFF, 6, 0], [0, 0x1F, 0, 0]]
    );
    let turns = calls(&recorder, HalOp::Transform);
    let place = |units: f64| (units * 65536.0) as i32;
    assert_eq!(turns[0][..9], [4096, 0, 0, 0, -4096, 0, 0, 0, 4096]);
    assert_eq!(turns[0][9..], [0, 0, place(5.0)]);
    assert_eq!(turns[1][..9], [0, 0, 4096, 0, -4096, 0, -4096, 0, 0]);
    assert_eq!(turns[1][9..], [0, place(1.0), place(0.125)]);
}

#[test]
fn a_mesh_is_another_one_far_away() {
    let level = "mesh crate crate.mesh beyond 20 ramp.mesh\nmesh room room.mesh
put crate 0 0 5\nput crate 0 0 20\nput crate 0 0 21";
    for (from, wanted) in [
        ("0.0", vec![0, 0, 1]),
        ("2.0", vec![0, 0, 0]),
        ("10.0", vec![0, 0]),
    ] {
        let source = format!("on start {{ space.open(L); camera.at.z = {from}; }}");
        let recorder = ran(level, &source, 1);
        let drawn: Vec<i32> = calls(&recorder, HalOp::Mesh).iter().map(|c| c[0]).collect();
        assert_eq!(drawn, wanted, "from {from}");
    }
    // One that no other line names is there all the same, and goes with the level.
    let program = try_compile(level, "on start { space.open(L); }").expect("it is right");
    assert_eq!(program.assets.space.meshes.len(), 3);
}

#[test]
fn a_level_does_not_look_like_the_one_before() {
    let source = "let NONE = level(\"empty.level\");
        on start { space.open(L); space.open(NONE); }";
    let level = format!("{HALL}light 0 1 0 #ff0000 #0000ff\nfog 5 6\nput crate 0 0 5");
    let recorder = ran(&level, source, 1);
    assert_eq!(calls(&recorder, HalOp::Mesh).len(), 0);
    assert_eq!(calls(&recorder, HalOp::Fog)[1], [65532, 65532]);
    assert_eq!(calls(&recorder, HalOp::Light)[1], [0, 0, 0, 0, 0x7FFF]);
    assert_eq!(calls(&recorder, HalOp::Backdrop)[1], [0x1F]);
    // The mesh of the first is there, once.
    let closed = "let CRATE = mesh(\"crate.mesh\"); on start { space.open(L); space.close(); }";
    let program = try_compile(&level, closed).expect("it is right");
    assert_eq!(program.assets.space.meshes.len(), 3);
    assert_eq!(calls(&run(&program, 1, &[]), HalOp::Mesh).len(), 0);
}

/// A thing that says where it is made.
pub(super) const GEM: &str = "struct Gem { n: u8 }
    @place fn gem(at: vec, n: u8 = 1, way: vec = vec(0.0, 0.0, 0.0)) -> Entity {
        log(n as i32); log((at.x * 1000.0) as i32); log((way.y + at.z) as i32);
        spawn(Pos { at: at }, Gem { n: n })
    }";

#[test]
fn things_are_made_with_their_place_and_values() {
    let level = "near 10\nthing gem -1.5 0 3 always n=7 way=vec(0.0,4.0,1.0)
thing gem 2.001 0 -3 always\nthing gem 9 9 9";
    let found = logs(level, GEM, "log(things.count(L, gem));");
    assert_eq!(found, [7, -1500, 7, 1, 2001, -3, 3]);
}

#[test]
fn things_come_and_go_with_the_camera() {
    let level = "near 10\nthing gem 0 0 15 n=1\nthing gem 9 0 0 n=2\nthing gem 0 99 -30 n=3";
    let source = format!(
        "{GEM}
        on start {{ space.open(L); }}
        system walk {{
            camera.at.z += 0.1;
            let mut there: i32 = 0;
            for (gem: Gem) {{ there = there * 10 + gem.n as i32; }}
            if screen.ticks == 1 || screen.ticks == 60 || screen.ticks == 140 {{ log(there); }}
            if screen.ticks == 150 {{ camera.at.z = -30.0; }}
            if screen.ticks == 153 {{ log(there); }}
        }}"
    );
    let logs = ran(level, &source, 160).logs;
    // The second at once, the first from 5 units on, the second gone from 10 on, and the
    // third as soon as the camera is there.
    let made = |n: i32, x: i32, z: i32| [n, x * 1000, z];
    let wanted = [made(2, 9, 0), made(1, 0, 15), made(3, 0, -30)];
    let [second, first, third] = wanted.map(|made| made.to_vec());
    let wanted = [second, vec![2], first, vec![21], vec![1], third, vec![3]].concat();
    assert_eq!(logs, wanted);
}

#[test]
fn a_floor_is_the_highest_below() {
    let level = format!("{HALL}put room 0 0 0\nput crate 4 0 0 yaw=8192\nput ramp -4 0 0");
    let body = [
        (0.0, 1.0, 0.0),
        (4.0, 3.0, 0.0),
        // Under the top of the crate, and beside its turned corner.
        (4.0, 1.9, 0.0),
        (4.9, 2.0, 0.9),
        (4.0, 2.0, 1.4),
        // Three quarters up the ramp.
        (-4.5, 5.0, 1.0),
        (-4.5, 1.25, 1.0),
        // At the wall, and outside.
        (-8.0, 0.0, 6.0),
        (-8.1, 0.0, 6.0),
        (900.0, 0.0, -900.0),
    ]
    .map(|(x, y, z)| format!("log((space.floor(vec({x:?}, {y:?}, {z:?})) * 10.0) as i32);"));
    let none = -10_000;
    let wanted = [0, 20, 0, 0, 20, 15, 0, 0, none, none];
    assert_eq!(logs(&level, "", &body.concat()), wanted);
    // Without a level there is nothing.
    let source = "on start { log(space.floor(vec(0.0, 0.0, 0.0)) as i32); }";
    assert_eq!(ran(&level, source, 0).logs, [-1000]);
}

#[test]
fn a_wall_holds_off_and_one_slides_along_it() {
    let level = format!("{HALL}put room 0 0 0\nput crate 0 0 0 hidden\nput crate 5 0 0 ghost");
    let slide = |from: [f64; 3], way: [f64; 3]| {
        let vec = |[x, y, z]: [f64; 3]| format!("vec({x:?}, {y:?}, {z:?})");
        let (from, way) = (vec(from), vec(way));
        let body = format!(
            "let at = space.slide({from}, {way}, 0.5, 1.5);
            log((at.x * 1000.0) as i32); log((at.y * 1000.0) as i32); log((at.z * 1000.0) as i32);"
        );
        let logs = logs(&level, "", &body);
        [logs[0], logs[1], logs[2]].map(|part| (f64::from(part) / 10.0).round() / 100.0)
    };
    // Along the wall in the north, which is where `z` is 6.
    assert_eq!(slide([3.0, 0.0, 5.4], [0.2, 0.0, 0.3]), [3.2, 0.0, 5.5]);
    // Into the corner of the room, and through nothing even with a great step.
    assert_eq!(slide([7.0, 0.0, 5.0], [30.0, 0.0, 30.0]), [7.5, 0.0, 5.5]);
    // Against the crate, over it, and through the ghost.
    assert_eq!(slide([-1.6, 0.0, 0.5], [0.4, 0.1, 0.0]), [-1.5, 0.1, 0.5]);
    assert_eq!(slide([-1.6, 2.0, 0.5], [0.4, 0.0, 0.0]), [-1.2, 2.0, 0.5]);
    assert_eq!(slide([3.0, 0.0, 0.0], [2.0, 0.0, 0.0]), [5.0, 0.0, 0.0]);
    // Around the corner of the crate, at the distance that a round body has.
    let [x, _, z] = slide([1.4, 0.0, 1.4], [-0.1, 0.0, -0.1]);
    let far = (x - 1.0).hypot(z - 1.0);
    assert!((far - 0.5).abs() < 0.01 && (x - z).abs() < 0.011, "{x} {z}");
}

/// One walks at random for a long time and is never in a wall, nor outside.
#[test]
fn nobody_gets_into_a_wall() {
    let crates = [
        (-3.0, 1.0, 8192),
        (3.0, -1.0, 3000),
        (4.5, 2.5, 60000),
        (6.5, 5.5, 5000),
    ];
    let puts = crates.map(|(x, z, yaw)| format!("put crate {x} 0 {z} yaw={yaw}\n"));
    let level = format!("{HALL}put room 0 0 0\n{}", puts.concat());
    let source = "let mut at: vec = vec(0.0, 0.0, 0.0);
        on start { space.open(L); }
        system walk {
            // The same way for a while, so that it pushes against what is there.
            let mut way = vec(0.0, 0.0, 0.1 + random(4) as fix * 0.2);
            way = way.turned(random(65535));
            for n in 0..40 {
                at = space.slide(at, way, 0.6, 1.0);
                log((at.x * 1000.0) as i32);
                log((at.z * 1000.0) as i32);
            }
        }";
    let logs = ran(&level, source, 1500).logs;
    assert_eq!(logs.len(), 120_000);
    let mut touched = [false; 5];
    for place in logs.chunks(2) {
        let [x, z] = [place[0], place[1]].map(|part| f64::from(part) / 1000.0);
        assert!(x.abs() < 8.0 && z.abs() < 6.0, "outside at {x} {z}");
        touched[4] |= x.abs() > 7.3 || z.abs() > 5.3;
        for (index, (left, near, yaw)) in crates.into_iter().enumerate() {
            let (sin, cos) = (f64::from(yaw) / 65536.0 * std::f64::consts::TAU).sin_cos();
            let (dx, dz) = (x - left, z - near);
            // In the crate's own way of looking.
            let own = [dx * cos - dz * sin, dx * sin + dz * cos];
            let [a, b] = own.map(|part| (part.abs() - 1.0).max(0.0));
            let far = a.hypot(b);
            assert!(far > 0.35, "{far} from crate {index} at {x} {z}");
            touched[index] |= far < 0.7;
        }
    }
    assert_eq!(touched, [true; 5]);
}

#[test]
fn mistakes_are_at_their_line_of_the_level() {
    let start = "on start { space.open(L); }";
    for (level, wanted) in [
        ("put", "a mesh is put somewhere with `put crate 1 0 -2.5`"),
        (
            "mesh a gone.mesh\nput a 0 0 0",
            "cannot read `gone.mesh`: no such file",
        ),
        (
            "mesh a bad.mesh",
            "`bad.mesh`, line 2: a point is written `point a 1 0.5 -1`",
        ),
        ("thing gem 0 0 0", "there is no thing `gem`"),
    ] {
        assert_eq!(
            problems(level, start),
            [format!("l.level:1: {wanted}")],
            "{level}"
        );
    }
    let far = "mesh wide wide.mesh\nput wide 499 0 0\nput wide 500 0 0";
    let found = problems(far, start);
    assert!(
        found[0].starts_with("l.level:3: it reaches farther than 511 units"),
        "{found:?}"
    );
    let source = format!("{GEM} {start}");
    let found = problems("\nthing gem 0 0 0 m=1", &source);
    assert_eq!(found, ["l.level:2: `gem` has no value `m`"]);
}

#[test]
fn floors_are_counted_before_there_are_a_million() {
    let level = "mesh many many.mesh\n".to_owned() + &"put many 0 0 0\n".repeat(512);
    let found = problems(&level, "on start { space.open(L); }");
    let wanted = "l.level:9: with this, the level has more than 16383 floors";
    assert_eq!(found, [wanted]);
}

#[test]
fn mistakes_in_what_can_be_placed_are_reported() {
    for (source, wanted) in [
        (
            "@place fn a(x: i16, y: i16) {}",
            "a level can only place `a` if it begins with its place",
        ),
        (
            "@place fn a(at: vec = vec(0.0, 0.0, 0.0)) {}",
            "a level can only place `a` if it begins with its place",
        ),
        ("@place(3) fn a(at: vec) {}", "expected `mesh`, found `i16`"),
        (
            "@place(C, 1, 2) fn a(at: vec) {}",
            "`@place` takes a life, and then a mesh or a figure and a yaw, or a texture, a frame and a size",
        ),
        (
            "on start { space.open(C); }",
            "expected `level`, found `mesh`",
        ),
        ("fn level() {}", "`level` is part of the language"),
    ] {
        let source = format!("let C = mesh(\"crate.mesh\"); {source}");
        assert_eq!(problems("", &source), [wanted], "{source}");
    }
    let right =
        "let C = mesh(\"crate.mesh\"); @place(always, C, yaw) fn a(at: vec, yaw: u16 = 0) {}";
    assert!(try_compile("thing a 0 0 0 yaw=9", right).is_ok());
}
