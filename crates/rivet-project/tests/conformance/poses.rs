//! The figures of a whole game: more poses than one table had room for when a turn took nine
//! of its numbers. Both machines show each as a program shows it that has nothing else.

use std::fmt::Write;

use crate::common::{machine, project};
use crate::figures::{BOX, LIMB};
use crate::levels;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};

type Picture = Vec<[u8; 4]>;

/// What was refused before: so many figures with so many poses each, in seven parts.
const FIGURES: usize = 22;
const POSES: usize = 80;
const PARTS: [&str; 7] = ["body", "head", "left", "right", "leg", "foot", "tail"];

/// The figures and poses that are looked at: the first ones, those around what was the end
/// of the table, turn 7,281 or pose 1,040, and the last ones.
const SHOWN: [(usize, usize); 4] = [(0, 1), (12, 79), (13, 1), (21, 79)];

/// A figure whose parts are turned in every pose as in no other pose of any.
fn figure(number: usize) -> String {
    let mut text = String::from("part body box.mesh 0 1.2 0\n");
    for (at, name) in PARTS.iter().enumerate().skip(1) {
        let side = at as f64 * 0.25 - 0.9;
        writeln!(text, "part {name} limb.mesh {side} 0.3 0 on=body").expect("a string");
    }
    text += "move act\n";
    let mut state = 1 + number as u32;
    for _ in 0..POSES {
        text += "pose 1";
        for name in PARTS {
            // The generator of Park and Miller, whose numbers have no pattern here.
            let turn = [(); 3].map(|()| {
                state = (u64::from(state) * 48_271 % 0x7FFF_FFFF) as u32;
                state % 360
            });
            let [yaw, pitch, roll] = turn;
            write!(text, " {name}={yaw},{pitch},{roll}").expect("a string");
        }
        text += "\n";
    }
    text
}

/// A game with some of the figures, which holds each of the poses in [`SHOWN`] for a second.
fn game(figures: impl Iterator<Item = usize>, shown: &[(usize, usize)]) -> (String, Unsaved) {
    let mut files = levels::files();
    files.extend([("box.mesh", BOX), ("limb.mesh", LIMB)].map(|(n, t)| (n.into(), t.into())));
    let mut source = String::new();
    for number in figures {
        files.insert(format!("f{number}.figure"), figure(number).into());
        writeln!(source, "let F{number} = figure(\"f{number}.figure\");").expect("a string");
    }
    let count = shown.len();
    let list = |all: Vec<String>| all.join(", ");
    let whose = list(shown.iter().map(|(who, _)| format!("F{who}")).collect());
    let ticks = list(shown.iter().map(|(_, pose)| pose.to_string()).collect());
    write!(
        source,
        "let WHOSE: [figure; {count}] = [{whose}]; let TICKS: [u16; {count}] = [{ticks}];
         on start {{
             space.light(vec(0.8, -0.6, 0.5), color(200, 190, 180), color(40, 48, 72));
             camera.at = vec(0.0, 1.0, -4.0);
             spawn(Pos {{ }}, Figure {{ figure: WHOSE[0], tick: TICKS[0], still: true }});
         }}
         system next {{
             let n = (screen.ticks / 60) as u16 % {count};
             for (figure: mut Figure) {{
                 figure.figure = WHOSE[n]; figure.tick = TICKS[n];
             }}
         }}"
    )
    .expect("a string");
    (source, files)
}

/// What the machine shows of each of so many poses.
fn pictures(machine: &mut dyn Machine, poses: usize) -> Vec<Picture> {
    // In the middle of the second that each has, as the console is some frames behind.
    let mut frames = 30;
    let mut shown = |_| {
        for _ in 0..std::mem::replace(&mut frames, 60) {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        machine.picture().as_chunks::<4>().0.to_vec()
    };
    (0..poses).map(&mut shown).collect()
}

#[test]
fn the_figures_of_a_whole_game_are_alike_on_both_machines() {
    let (source, files) = game(0..FIGURES, &SHOWN);
    let [pc, console, nintendo] = Target::SPACE.map(|target| {
        let mut machine = machine(&source, &files, target);
        pictures(machine.as_mut(), SHOWN.len())
    });
    for (at, (pc, console)) in pc.iter().zip(&console).enumerate() {
        looks_like(pc, &nintendo[at], 15, &format!("{:?}", SHOWN[at]));
        let wrong = difference(pc, console).len();
        assert!(wrong <= 200, "{wrong} differ in {:?}", SHOWN[at]);
        assert!(pc.iter().any(|pixel| *pixel != pc[0]), "nothing is there");
    }
}

#[test]
fn a_pose_is_the_same_in_a_game_with_all_the_others() {
    let (source, files) = game(0..FIGURES, &SHOWN);
    let all = pictures(machine(&source, &files, Target::Pc3d).as_mut(), SHOWN.len());
    for (shown, among_all) in SHOWN.into_iter().zip(all) {
        let (source, files) = game(std::iter::once(shown.0), &[shown]);
        let mut alone = machine(&source, &files, Target::Pc3d);
        let alone = pictures(alone.as_mut(), 1);
        assert!(among_all == alone[0], "{shown:?} is another pose among all");
    }
}

#[test]
fn no_two_poses_of_that_game_share_a_turn() {
    let (source, mut files) = game(0..FIGURES, &SHOWN);
    files.insert("src/main.rv".into(), source.into());
    let program = project(&files).check(Target::Pc3d, &files);
    let program = program.expect("it compiles");
    let held = |name: &str| {
        let table = program.tables.iter().find(|table| table.name == name);
        table.expect("a table of the library").data.len()
    };
    assert_eq!(held("__POSE_STANCES"), FIGURES * POSES);
    assert_eq!(held("__STANCE_TURN"), FIGURES * POSES * PARTS.len());
    // Two may be alike to 4096 parts. Before, there was room for 7,281.
    let turns = held("__TURN_XX");
    assert!(turns > 12_000, "only {turns} turns");
}
