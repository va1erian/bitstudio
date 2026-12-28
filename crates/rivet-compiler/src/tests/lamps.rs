//! Lamps: which of them shine on what is drawn, and how.

use rivet_mir::{HalOp, Target};

use super::levels::{HALL, Project, calls, ran};
use super::rooms::{added, in_room, ways, written};
use super::{Recorder, options, run};
use crate::{Source, compile};

/// A lamp that reaches 10 units, in a red with 31 parts.
fn lamp(at: [f64; 3]) -> String {
    format!("space.lamp({}, 10.0, color(255, 0, 0));", written(at))
}

/// The operations of lamps before each mesh that is drawn.
fn shone(recorder: &Recorder) -> Vec<Vec<&[i32]>> {
    let mut meshes = vec![Vec::new()];
    for (op, args) in &recorder.calls {
        match op {
            HalOp::Lamp | HalOp::Glow => meshes.last_mut().expect("there is one").push(&args[..]),
            HalOp::Mesh => meshes.push(Vec::new()),
            _ => {}
        }
    }
    assert!(meshes.pop().expect("there is one").is_empty());
    meshes
}

#[test]
fn a_mesh_of_a_level_sees_a_lamp_from_its_place() {
    let level = format!("{HALL}put crate 3 0.5 5");
    for (quarters, mirrored) in ways() {
        let lamp = lamp(in_room([4.0, 2.5, 4.25], quarters, mirrored));
        let start = format!("on start {{ {} {lamp} }}", added(quarters, mirrored));
        let recorder = ran(&level, &start, 1);
        assert_eq!(calls(&recorder, HalOp::Glow).len(), 0);
        let lamps = calls(&recorder, HalOp::Lamp);
        assert_eq!(lamps, [[64, 128, -48, 640, 31]], "{quarters} {mirrored}");
    }
}

#[test]
fn a_mesh_that_is_turned_sees_a_lamp_from_another_side() {
    // Its front is to the right, where the lamp is.
    let level = format!("{HALL}put crate 0 0 5 yaw=16384");
    // So is that of one that a game draws, which is on its back besides.
    let source = format!(
        "let CRATE = mesh(\"crate.mesh\");
         on start {{
             space.open(L); {}
             space.draw(CRATE, vec(0.0, 0.0, 5.0), 16384, 49152, 0, color(255, 255, 255));
         }}",
        lamp([4.0, 0.0, 5.0])
    );
    let recorder = ran(&level, &source, 1);
    let found = calls(&recorder, HalOp::Lamp);
    assert_eq!(found, [[0, -256, 0, 640, 31], [0, 0, 256, 640, 31]]);
}

#[test]
fn all_others_get_one_amount_from_the_side_of_the_lamps() {
    let level = format!("{HALL}put crate 0 0 5");
    let glows = |lamps: &str, place: &str| {
        let body = format!("{lamps} space.draw(RAMP, {place}, 5000, 0, 0, color(255, 255, 255));");
        let source = format!("let RAMP = mesh(\"ramp.mesh\"); on start {{ {body} }}");
        let recorder = ran(&level, &source, 0);
        assert_eq!(calls(&recorder, HalOp::Lamp).len(), 0);
        let glows = calls(&recorder, HalOp::Glow);
        glows.iter().map(|glow| glow.to_vec()).collect::<Vec<_>>()
    };
    let place = "vec(0.0, 1.0, 9.0)";
    // At half of its reach a lamp has three quarters of its light. What is up here is
    // called down by the console.
    let right = glows(&lamp([5.0, 1.0, 9.0]), place);
    assert_eq!(right, [[4096, 0, 0, 23]]);
    assert_eq!(glows(&lamp([0.0, 6.0, 9.0]), place), [[0, -4096, 0, 23]]);
    // Two on both sides add up, and come from nowhere but for what is rounded.
    let both = lamp([5.0, 1.0, 9.0]) + &lamp([-5.0, 1.0, 9.0]);
    let both = glows(&both, place);
    assert!(
        both[0][0].abs() < 4 && both[0][1..] == [0, 0, 31],
        "{both:?}"
    );
    // One that is near comes less from a side, and one in its middle from nowhere.
    let near = glows(&lamp([1.25, 1.0, 9.0]), place);
    assert!((2040..2056).contains(&near[0][0]), "{near:?}");
    assert_eq!(glows(&lamp([0.0, 1.0, 9.0]), place), [[0, 0, 0, 31]]);
    // In the corner of the cube around a lamp there is no light.
    let none: [[i32; 4]; 0] = [];
    assert_eq!(glows(&lamp([8.0, 9.0, 9.0]), place), none);
    assert_eq!(glows(&lamp([11.0, 1.0, 9.0]), place), none);
}

#[test]
fn a_shutter_is_lit_the_same_whoever_draws_it() {
    let level = format!("{HALL}put crate 0 0 5");
    let source = format!(
        "let CRATE = mesh(\"crate.mesh\");
         on start {{ {} space.draw(CRATE, vec(1.0, 0.0, 5.0), 0, 0, 0, color(255, 255, 255)); }}",
        lamp([2.0, 0.0, 5.0])
    );
    let recorder = ran(&level, &source, 0);
    assert_eq!(calls(&recorder, HalOp::Lamp), [[64, 0, 0, 640, 31]]);
}

#[test]
fn lamps_shine_for_one_frame_on_what_comes_after_them() {
    let level = format!("{HALL}put crate 0 0 5");
    let source = format!(
        "let CRATE = mesh(\"crate.mesh\"); let mut n: u8 = 0;
         on start {{ space.open(L); }}
         system show {{
             n += 1;
             if n == 2 {{ return; }}
             space.draw(CRATE, vec(0.0, 0.0, 6.0), 0, 0, 0, color(255, 255, 255));
             {}
         }}",
        lamp([0.0, 0.0, 5.0])
    );
    let recorder = ran(&level, &source, 3);
    let shone = shone(&recorder);
    let counts: Vec<usize> = shone.iter().map(Vec::len).collect();
    // In each frame the drawn crate is first, and that of the level last.
    assert_eq!(counts, [0, 1, 0, 0, 1]);
}

#[test]
fn there_are_four_lamps_and_only_those_that_reach_a_mesh_shine_on_it() {
    let level = format!("{HALL}put crate 0 0 5");
    let shone = |lamps: &[String]| {
        let start = format!("on start {{ space.open(L); {} }}", lamps.concat());
        let recorder = ran(&level, &start, 1);
        let lamps = calls(&recorder, HalOp::Lamp).into_iter();
        lamps.map(|lamp| lamp[0]).collect::<Vec<_>>()
    };
    let lamps = [1.0, 2.0, 3.0, 4.0, 5.0].map(|x| lamp([x, 0.0, 5.0]));
    assert_eq!(shone(&lamps), [64, 128, 192, 256]);
    // The corners of the crate are at most 2.5 units from its place.
    let lamps = [12.0, 14.0, 20.0].map(|x| lamp([x, 0.0, 5.0]));
    assert_eq!(shone(&lamps), [768]);
}

#[test]
fn a_reach_is_held_within_what_can_be_worked_out() {
    let level = format!("{HALL}put crate 0 0 5");
    for (reach, found) in [
        ("0.5", Some(128)),
        ("500.0", Some(4096)),
        ("0.0", None),
        ("-3.0", None),
    ] {
        let lamp = format!("space.lamp(vec(0.0, 0.0, 5.0), {reach}, color(255, 0, 0));");
        let recorder = ran(&level, &format!("on start {{ space.open(L); {lamp} }}"), 1);
        let reaches = calls(&recorder, HalOp::Lamp).into_iter();
        let reaches: Vec<i32> = reaches.map(|lamp| lamp[3]).collect();
        assert_eq!(reaches, Vec::from_iter(found), "{reach}");
    }
}

#[test]
fn rounds_that_are_not_shown_leave_no_lamp_behind() {
    let level = format!("{HALL}put crate 0 0 5");
    let lamp = lamp([0.0, 0.0, 5.0]);
    let text = format!(
        "let L = level(\"l.level\"); on start {{ space.open(L); }} system light {{ {lamp} }}"
    );
    let name = "main.rv".into();
    let halves = crate::Options {
        rate: crate::Rate::Half,
        pack_pictures: false,
        ..options(Target::Ps1)
    };
    let program = compile(&[Source { name, text }], &Project(&level), &halves);
    let recorder = run(&program.expect("it compiles"), 3, &[]);
    let counts: Vec<usize> = shone(&recorder).iter().map(Vec::len).collect();
    assert_eq!(counts[1..], [1, 1], "{counts:?}");
}
