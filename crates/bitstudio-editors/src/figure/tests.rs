//! What is shown of a figure and when.

use rivet_space::Level;
use rivet_space::figure::{Figure, Move};

use super::{Model, Orbit, Player, floor, length};
use crate::level::{Body, Shot, View};

const TEXT: &str = "part body body.mesh 0 1 0\n\
    part arm arm.mesh 1 0 0 on=body\n\
    part hand 1 0 0 on=arm\n\
    move wave\npose 6\npose 3 arm=0,0,90\npose 9 body=0,0,0,0,1,0 arm=off\n\
    move fall once\npose 10\npose 20 body=0,90,0\n";

/// A square of one unit that looks up.
const MESH: &str = "point a 0 0 0\npoint b 0 0 1\npoint c 1 0 1\npoint d 1 0 0\n\
    face a b c d #ffffff\n";

fn files(path: &str) -> Result<Vec<u8>, String> {
    match path {
        "a.figure" => Ok(TEXT.into()),
        "bones.figure" => Ok("part body 0 1 0\nmove stand\npose 1\n".into()),
        "far.figure" => Ok("part body 0 60 0\nmove go\npose 1 body=0,0,0,0,9,0\n".into()),
        "body.mesh" | "arm.mesh" => Ok(MESH.into()),
        "bat.figure" => Ok("part body bat.mesh 0 0 0\nmove fly\npose 1\n".into()),
        "bat.mesh" => Ok(cube(0.125).into()),
        "giant.figure" => Ok("part body giant.mesh 0 0 0\nmove stand\npose 1\n".into()),
        "giant.mesh" => Ok(cube(2.0).into()),
        _ => Err("it is not there".into()),
    }
}

/// The text of a cube that goes so far from its middle.
fn cube(half: f64) -> String {
    let side = |far: bool| if far { half } else { -half };
    let point = |number: usize| {
        let [x, y, z] = [0, 1, 2].map(|axis| side(number >> axis & 1 == 1));
        format!("point p{number} {x} {y} {z}\n")
    };
    let faces = [
        "0 2 3 1", "4 5 7 6", "0 4 6 2", "1 3 7 5", "2 6 7 3", "0 1 5 4",
    ];
    let face = |face: &str| format!("face p{} #80c040\n", face.replace(' ', " p"));
    (0..8).map(point).chain(faces.map(face)).collect()
}

fn model() -> Model {
    Model::read(&files, "a.figure").unwrap()
}

fn movement(number: usize) -> Move {
    Figure::parse(TEXT).unwrap().moves.remove(number)
}

#[test]
fn a_pose_shows_the_parts_where_they_stand() {
    let model = model();
    assert_eq!((model.parts(), model.faces()), (3, 2));
    let at = |pose| {
        let bodies = model.bodies(0, pose);
        bodies.iter().map(|body| body.at).collect::<Vec<_>>()
    };
    assert_eq!(at(0), [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]);
    // Without its arm, and as far up as the pose says.
    assert_eq!(at(2), [[0.0, 2.0, 0.0]]);
}

#[test]
fn joints_hang_on_each_other() {
    let model = model();
    let joints = model.joints(0, 1);
    let names: Vec<&str> = joints.iter().map(|joint| joint.name).collect();
    assert_eq!(names, ["body", "arm", "hand"]);
    assert_eq!(joints[0].on, None);
    assert_eq!(joints[2].on, Some([1.0, 1.0, 0.0]));
    // Rolled by a quarter of a turn, the hand is straight over the arm.
    let [x, y, _] = joints[2].at;
    assert!((x - 1.0).abs() < 1e-6 && (y - 1.0).abs() > 0.99, "{x} {y}");
    // What is on a part that is gone is gone too.
    assert_eq!(model.joints(0, 2).len(), 1);
}

#[test]
fn what_is_only_bones_has_a_place_too() {
    let bones = Model::read(&files, "bones.figure").unwrap();
    assert!(bones.is_bare() && !model().is_bare());
    assert_eq!(bones.around(0), ([0.0, 1.0, 0.0], 0.0));
}

#[test]
fn the_camera_sees_all_of_a_movement() {
    let model = model();
    for number in [0, 1] {
        let mut orbit = Orbit::new();
        let (middle, reach) = model.around(number);
        orbit.show(middle, reach);
        let view = View::new(orbit.eye(), 320, 240);
        for pose in 0..model.moves()[number].poses.len() {
            let bodies = model.bodies(number, pose);
            for spot in bodies.iter().flat_map(Body::edges).flatten() {
                let [x, y] = view.pixel(spot).unwrap();
                assert!((0.0..320.0).contains(&x) && (0.0..240.0).contains(&y));
            }
        }
    }
}

#[test]
fn a_bat_is_seen_as_well_as_a_giant() {
    let level = Level::begun();
    let picture = |path: &str, [width, height]: [u32; 2]| {
        let model = Model::read(&files, path).unwrap();
        let (middle, reach) = model.around(0);
        let mut orbit = Orbit::new();
        orbit.show(middle, reach);
        let shot = Shot {
            level: &level,
            textures: &[],
            closer: orbit.closer(),
        };
        let view = View::new(orbit.eye(), width, height);
        shot.draw(&view, &model.bodies(0, 0), false)
    };
    for size in [[640, 480], [373, 270], [320, 240]] {
        let (bat, giant) = (picture("bat.figure", size), picture("giant.figure", size));
        let (bat, giant) = (bat.pixels(), giant.pixels());
        let seen = giant.iter().filter(|color| **color != giant[0]).count();
        assert!(seen > giant.len() / 5, "{seen} of {size:?}");
        let other = bat.iter().zip(giant).filter(|(a, b)| a != b).count();
        assert!(other < giant.len() / 100, "{other} of {size:?}");
    }
}

#[test]
fn one_goes_around_a_figure_and_begins_before_it() {
    let mut orbit = Orbit::new();
    orbit.show([0.0, 1.0, 0.0], 1.0);
    // It looks along `z`, so one sees its face from there.
    assert!(orbit.eye().at[2] > 1.0, "{:?}", orbit.eye().at);
    let far = |orbit: &Orbit| {
        let [x, y, z] = orbit.eye().at;
        (x * x + (y - 1.0).powi(2) + z * z).sqrt()
    };
    let before = far(&orbit);
    // What is before follows the hand.
    let place = |orbit: &Orbit| {
        View::new(orbit.eye(), 320, 240)
            .pixel([0.0, 1.0, 0.5])
            .unwrap()
    };
    let old = place(&orbit);
    orbit.turn(0x400, 0x400);
    let new = place(&orbit);
    assert!(new[0] > old[0] && new[1] > old[1], "{old:?} {new:?}");
    assert!((far(&orbit) - before).abs() < 1e-6);
    orbit.nearer(2);
    assert!(far(&orbit) < before);
    orbit.nearer(-1000);
    assert!(far(&orbit).is_finite());
}

#[test]
fn a_movement_goes_round_or_stays_at_its_end() {
    let (wave, fall) = (movement(0), movement(1));
    assert_eq!((length(&wave), length(&fall)), (18, 30));
    let mut player = Player::default();
    let mut after = |ticks: f64, one: &Move| {
        player.pass(ticks / 60.0, one);
        (player.pose(one), player.is_playing())
    };
    assert_eq!(after(5.0, &wave), (0, true));
    assert_eq!(after(1.5, &wave), (1, true));
    assert_eq!(after(3.0, &wave), (2, true));
    // Also when a whole round was missed.
    assert_eq!(after(36.0 + 9.0, &wave), (0, true));
    player.start();
    player.pass(1.0, &fall);
    assert_eq!((player.pose(&fall), player.is_playing()), (1, false));
    assert_eq!(player.at(), 30.0);
    player.play(&fall);
    assert_eq!((player.at(), player.is_playing()), (0.0, true));
}

#[test]
fn a_slow_movement_takes_longer() {
    let wave = movement(0);
    let mut player = Player::default();
    player.speed = 0.25;
    player.pass(20.0 / 60.0, &wave);
    assert_eq!(player.pose(&wave), 0);
    player.pass(5.0 / 60.0, &wave);
    assert_eq!(player.pose(&wave), 1);
}

#[test]
fn one_steps_from_pose_to_pose() {
    let wave = movement(0);
    let mut player = Player::default();
    let mut step = |by| {
        player.step(by, &wave);
        (player.pose(&wave), player.at(), player.is_playing())
    };
    assert_eq!(step(1), (1, 6.0, false));
    assert_eq!(step(1), (2, 9.0, false));
    assert_eq!(step(1), (0, 0.0, false));
    assert_eq!(step(-1), (2, 9.0, false));
    player.go_to(99.0, &wave);
    assert_eq!((player.at(), player.pose(&wave)), (18.0, 2));
    // It halted there, and goes on from the begin.
    player.play(&wave);
    assert_eq!(player.at(), 0.0);
    player.go_to(17.0, &movement(1));
    player.keep_in(&Move {
        poses: wave.poses[..1].to_vec(),
        ..wave.clone()
    });
    assert_eq!(player.at(), 6.0);
}

#[test]
fn what_the_compiler_refuses_is_not_shown() {
    let problem = |path| Model::read(&files, path).err().unwrap();
    assert!(problem("none.figure").contains("cannot read `none.figure`"));
    let far = problem("far.figure");
    assert!(
        far.contains("far.figure") && far.contains("more than"),
        "{far}"
    );
}

#[test]
fn the_floor_is_seen_from_above() {
    let floor = floor();
    let mut orbit = Orbit::new();
    orbit.show([0.0; 3], 2.0);
    let ray = View::new(orbit.eye(), 320, 240).ray([160.0, 120.0]);
    assert!(Body::floor(&floor).meets(&ray).is_some());
}
