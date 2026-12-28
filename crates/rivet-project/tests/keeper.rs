//! Plays `examples/keeper`, in which somebody in eleven parts walks, on both of its machines.

use rivet_machine::script::Script;
use rivet_project::{Game, Project, Target, Unsaved};

/// To the lamp on the left and to the one behind the bushes, with a try on the way.
const ROUND: &str = "20 1 a\n24 1 none\n100 1 left\n250 1 up\n290 1 none\n300 1 a\n304 1 none\n\
    370 1 up+right\n480 1 up\n660 1 none\n670 1 a\n674 1 none";

/// What a program logs that has `probe` behind the example, one line for each number.
fn played(probe: &str, target: Target) -> Vec<i32> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/keeper");
    let project = Project::open(folder).expect("the example");
    let source = std::fs::read_to_string(format!("{folder}/src/main.rv")).expect("its source");
    let files = Unsaved::from([("src/main.rv".into(), format!("{source}\n{probe}").into())]);
    let program = project.check(target, &files).expect("it is right");
    let game = Game::build(&program).expect("it fits");
    let mut machine = game.machine().expect("it loads");
    let script = Script::parse(ROUND).expect("a script");
    let mut lines = Vec::new();
    for frame in 0..760 {
        machine.step(script.pads(frame)).expect("it runs");
        lines.extend(machine.take_log());
    }
    lines
        .iter()
        .map(|line| line.parse().expect("a number"))
        .collect()
}

#[test]
fn the_keeper_lights_the_lamps_that_are_reached() {
    for target in Target::SPACE {
        let left = played("system probe { log(left); }", target);
        // Nothing is in reach at the start.
        assert_eq!(left[..300].iter().min(), Some(&3));
        assert_eq!(left.last(), Some(&1), "{target:?}");
    }
}

#[test]
fn one_leg_is_in_front_and_one_behind() {
    // On the way straight up, at the moment where the legs are farthest apart.
    let probe = "let mut last: vec = vec(0.0, 0.0, 0.0);
        system probe {
            if screen.ticks > 500 && screen.ticks < 600 && hero[Figure].tick == 12 {
                let foot = space.part(hero, \"foot\");
                let other = space.part(hero, \"leftfoot\");
                log(((foot.z - hero[Pos].at.z) * 100.0) as i32);
                log(((other.z - hero[Pos].at.z) * 100.0) as i32);
            }
        }";
    for target in Target::SPACE {
        let ways = played(probe, target);
        assert!(ways.len() >= 6, "{ways:?}");
        for both in ways.chunks(2) {
            assert!(both[0] * both[1] < 0, "{both:?}");
        }
    }
}
