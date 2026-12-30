//! Plays `examples/keeper`, in which somebody in eleven parts walks, on both of its machines.

use rivet_machine::script::Script;
use rivet_machine::{Machine, Pad};
use rivet_project::{Game, Project, Target, Unsaved};

/// To the lamp on the left and to the one behind the bushes, with a try on the way.
const ROUND: &str = "20 1 a\n24 1 none\n100 1 left\n250 1 up\n290 1 none\n300 1 a\n304 1 none\n\
    370 1 up+right\n480 1 up\n660 1 none\n670 1 a\n674 1 none";

/// The example with `probe` behind it.
fn keeper(probe: &str, target: Target) -> Box<dyn Machine> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/keeper");
    let project = Project::open(folder).expect("the example");
    let source = std::fs::read_to_string(format!("{folder}/src/main.rv")).expect("its source");
    let files = Unsaved::from([("src/main.rv".into(), format!("{source}\n{probe}").into())]);
    let program = project.check(target, &files).expect("it is right");
    let game = Game::build(&program).expect("it fits");
    game.machine().expect("it loads")
}

/// What a program logs that has `probe` behind the example, one line for each number.
fn played(probe: &str, target: Target) -> Vec<i32> {
    round(keeper(probe, target).as_mut()).0
}

/// Plays the round, and gives the numbers that were logged and how loud it was.
fn round(machine: &mut dyn Machine) -> (Vec<i32>, f32) {
    let script = Script::parse(ROUND).expect("a script");
    let mut lines = Vec::new();
    let mut audio = Vec::new();
    for frame in 0..760 {
        machine.step(script.pads(frame)).expect("it runs");
        lines.extend(machine.take_log());
        machine.take_audio(&mut audio);
    }
    let numbers = lines.iter().map(|line| line.parse().expect("a number"));
    let power: f32 = audio.iter().flatten().map(|sample| sample * sample).sum();
    (numbers.collect(), (power / audio.len() as f32).sqrt())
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

/// The two lamps of the round burn again on another machine that has what was saved.
#[test]
fn the_lamps_still_burn_the_next_time() {
    for target in Target::SPACE {
        let probe = "system probe { log(left); }";
        let mut first = keeper(probe, target);
        round(first.as_mut());
        let saved = first.take_save().expect("it saved");
        let mut second = keeper(probe, target);
        second.insert_save(&saved);
        for _ in 0..60 {
            second.step([Pad(0); 2]).expect("it runs");
        }
        let left = second.take_log();
        assert!(
            !left.is_empty() && left.iter().all(|n| n == "1"),
            "{left:?}"
        );
    }
}

/// The feet come down as often as steps are to be heard, and the whole is as loud on both.
#[test]
fn the_round_is_heard() {
    let probe = "system probe {
        let mut steps = 0;
        for (figure: Figure, own: Keeper) {
            if figure.plays == movement(\"walk\") && (figure.tick == FOOT || figure.tick == OTHER) { steps = 1; }
        }
        log(steps as i32);
    }";
    let steps: i32 = played(probe, Target::Pc3d).iter().sum();
    assert!((20..40).contains(&steps), "{steps} steps");
    let [pc, consoles @ ..] = Target::SPACE.map(|target| round(keeper("", target).as_mut()).1);
    for console in consoles {
        assert!(
            pc > 0.03 && (0.85..1.18).contains(&(console / pc)),
            "{consoles:?} and {pc}"
        );
    }
}

/// In a pause nobody walks, although the pad says so, and no step is heard again and again.
#[test]
fn start_stops_the_round() {
    let probe =
        "system probe { log((hero[Pos].at.x * 100.0) as i32); log(hero[Figure].tick as i32); }";
    let script =
        "60 1 left\n120 1 left+start\n122 1 left\n220 1 left+start\n222 1 left\n280 1 none";
    let script = Script::parse(script).expect("a script");
    for target in Target::SPACE {
        let mut machine = keeper(probe, target);
        let mut seen: Vec<Vec<String>> = Vec::new();
        for frame in 0..280 {
            machine.step(script.pads(frame)).expect("it runs");
            // A PlayStation draws every other frame.
            let lines = machine.take_log();
            seen.push(if lines.is_empty() {
                seen.last().cloned().unwrap_or_default()
            } else {
                lines
            });
        }
        let paused = &seen[130];
        assert!(seen[130..215].iter().all(|now| now == paused), "{target:?}");
        assert_ne!(&seen[110], paused, "{target:?}");
        assert_ne!(&seen[270], paused, "{target:?}");
    }
}
