//! The example game starts, plays by itself and is not silent.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

fn bricks(target: Target) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/bricks");
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

/// How many pixels of the brick area are as bright as a brick's top edge.
fn highlights(machine: &dyn Machine) -> usize {
    let width = machine.size().0 as usize * 4;
    let rows = &machine.picture()[width * 40..width * 104];
    let pixels = rows.chunks(4);
    pixels
        .filter(|p| p[..3].iter().all(|part| *part > 240))
        .count()
}

fn play(target: Target) {
    let mut machine = bricks(target);
    let mut sound = Vec::new();
    let mut before = 0;
    // Nobody moves the paddle: much later the game is lost and the wall whole.
    for frame in 0..900 {
        let mut pad = Pad(0);
        // Leaves the title screen, which a Super Nintendo shows after a second and a
        // half, then serves the ball.
        pad.set(Button::Start, frame == 120);
        pad.set(Button::A, frame > 200 && frame % 60 == 0);
        machine.step([pad, Pad(0)]).expect("it runs");
        machine.take_audio(&mut sound);
        if frame == 199 {
            before = highlights(machine.as_ref());
        }
    }
    let after = highlights(machine.as_ref());
    assert!(
        before > 800,
        "{}: no wall of bricks, {before}",
        target.title()
    );
    assert!(after < before, "{}: no brick broke", target.title());
    assert!(
        sound.iter().any(|s| s[0].abs() > 0.02),
        "{} is silent",
        target.title()
    );
}

#[test]
fn it_plays_on_the_pc() {
    play(Target::Pc);
}

#[test]
fn it_plays_on_the_mega_drive() {
    play(Target::MegaDrive);
}

#[test]
fn it_plays_on_the_super_nintendo() {
    play(Target::Snes);
}

/// Two minutes of the demo, which serves, catches capsules and loses lives,
/// break no rule that the virtual machine checks.
#[test]
fn the_demo_runs_for_long() {
    let mut machine = bricks(Target::Pc);
    for _ in 0..7200 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}
