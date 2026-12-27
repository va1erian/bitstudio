//! Plays `examples/yard`, the 3D game to walk around in, on both of its machines.

use rivet_machine::script::Script;
use rivet_project::{Game, Project, Target, Unsaved};

/// What a program logs that has `probe` behind the example, one line for each number.
fn played(probe: &str, script: &str, frames: u32, target: Target) -> Vec<i32> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/yard");
    let project = Project::open(folder).expect("the example");
    let source = std::fs::read_to_string(format!("{folder}/src/main.rv")).expect("its source");
    let files = Unsaved::from([("src/main.rv".into(), format!("{source}\n{probe}").into())]);
    let program = project.check(target, &files).expect("it is right");
    let mut machine = Game::build(&program)
        .expect("it fits")
        .machine()
        .expect("it loads");
    let script = Script::parse(script).expect("a script");
    let mut lines = Vec::new();
    for frame in 0..frames {
        machine.step(script.pads(frame)).expect("it runs");
        lines.extend(machine.take_log());
    }
    lines
        .iter()
        .map(|line| line.parse().expect("a number"))
        .collect()
}

/// The part of the game, as a number.
const PART: &str = "fn number() -> i32 {
    if part == Part::Title { return 0; }
    if part == Part::Playing { return 1; }
    if part == Part::Won { 2 } else { 3 }
}";

#[test]
fn whoever_stands_still_is_lost() {
    let probe = format!("{PART} system probe {{ if screen.ticks % 64 == 0 {{ log(number()); }} }}");
    for target in Target::SPACE {
        let parts = played(&probe, "150 1 a\n152 1 none", 2400, target);
        assert_eq!(parts[..2], [0, 0], "nothing happens before the button");
        assert_eq!(parts[3], 1);
        assert_eq!(parts.last(), Some(&3));
        assert!(parts.is_sorted(), "{parts:?}");
    }
}

#[test]
fn whoever_finds_all_gems_wins() {
    // It is as if one stood on a gem, from time to time.
    let probe = format!(
        "{PART} system probe {{
            if part == Part::Playing && screen.ticks % 32 == 0 {{
                for (pos: Pos, Gem) {{ feet.x = pos.at.x; feet.z = pos.at.z; }}
            }}
            if screen.ticks % 32 == 16 {{ log(number() * 100 + left); }}
        }}"
    );
    for target in Target::SPACE {
        let log = played(&probe, "10 1 a\n12 1 none", 500, target);
        assert_eq!(log.last(), Some(&200), "{log:?}");
        let gems: Vec<i32> = log.iter().map(|n| n % 100).collect();
        assert!(gems.is_sorted_by(|a, b| a >= b), "{gems:?}");
    }
}

/// Nobody is lost while walking.
const ENDLESS: &str = "system endless { if part == Part::Playing { sight = 15.0; } }";

#[test]
fn nobody_walks_through_walls_or_crates() {
    // In a crate there is a floor over one's knees.
    let probe = "system probe {
        let mut most = camera.at.x.abs().max(camera.at.z.abs());
        if space.floor(feet + vec(0.0, 3.0, 0.0)) > feet.y + 0.5 { most = 99.0; }
        log((most * 100.0) as i32);
    }";
    let walk = "10 1 a\n12 1 up\n500 1 up+right\n560 1 up\n900 1 b+left\n1300 1 up+left\n1340 1 up";
    let far = played(&format!("{probe} {ENDLESS}"), walk, 1700, Target::Pc3d);
    let farthest = far.iter().max();
    assert!(
        farthest.is_some_and(|far| (1000..=1131).contains(far)),
        "{farthest:?}"
    );
}

#[test]
fn a_ramp_leads_to_the_gem_on_the_terrace() {
    let probe = format!(
        "{ENDLESS} system probe {{
            if screen.ticks % 8 == 0 {{ log((feet.y * 100.0) as i32); log(left); }}
        }}"
    );
    // To the right as far as one can go, then to the left and up.
    let walk = "10 1 a\n12 1 right\n58 1 up\n202 1 left\n248 1 up\n420 1 none";
    for target in Target::SPACE {
        let log = played(&probe, walk, 440, target);
        let (heights, left): (Vec<i32>, Vec<i32>) = log.chunks(2).map(|n| (n[0], n[1])).unzip();
        assert!(heights.is_sorted(), "{heights:?}");
        assert!(heights.iter().any(|high| (40..110).contains(high)));
        assert_eq!((heights.last(), left.last()), (Some(&150), Some(&7)));
    }
}
