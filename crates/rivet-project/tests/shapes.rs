//! The demo of solids made of balls keeps up with the display.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

/// Until the sky, the sines and the shapes are made.
const STARTING: u32 = 120;
/// Seven shapes of 420 frames each.
const CYCLE: u32 = 7 * 420;

fn shapes(target: Target) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/shapes");
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

/// The frames of a whole cycle that showed the picture of the one before. The
/// words move with every picture the game makes, so these are the late ones.
fn repeated(target: Target) -> Vec<u32> {
    let mut machine = shapes(target);
    let mut before = Vec::new();
    let mut repeated = Vec::new();
    for frame in 0..STARTING + CYCLE {
        machine.step([Pad(0); 2]).expect("it runs");
        if frame >= STARTING && machine.picture() == before {
            repeated.push(frame);
        }
        before.clear();
        before.extend_from_slice(machine.picture());
    }
    repeated
}

#[test]
fn every_frame_is_new_on_the_pc() {
    assert_eq!(repeated(Target::Pc), []);
}

#[test]
fn every_frame_is_new_on_the_mega_drive() {
    assert_eq!(repeated(Target::MegaDrive), []);
}

#[test]
fn every_frame_is_new_on_the_super_nintendo() {
    assert_eq!(repeated(Target::Snes), []);
}

/// Pictures, among so many, in which the solid moved. The number of pictures per second may
/// change without it, and so may a few pixels of the sky of a Mega Drive, which sets its
/// colours while the line is drawn.
fn moved(machine: &mut dyn Machine, frames: u32) -> u32 {
    const FEW: usize = 64;
    let mut before = machine.picture().to_vec();
    let mut moved = 0;
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
        let pairs = before.chunks(4).zip(machine.picture().chunks(4));
        moved += u32::from(pairs.filter(|(a, b)| a != b).count() > FEW);
        before.copy_from_slice(machine.picture());
    }
    moved
}

/// Longer than a shape is shown, so that a pause that only stopped the turning is found.
#[test]
fn start_stops_the_solid_and_lets_it_go_on() {
    for target in Target::FLAT {
        let mut machine = shapes(target);
        let machine = machine.as_mut();
        for _ in 0..STARTING + 100 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let mut start = Pad(0);
        start.set(Button::Start, true);
        machine.step([start, Pad(0)]).expect("it runs");
        moved(machine, 4);
        let title = target.title();
        assert_eq!(moved(machine, 500), 0, "a pause on {title}");
        machine.step([start, Pad(0)]).expect("it runs");
        moved(machine, 4);
        assert_eq!(moved(machine, 60), 60, "after it on {title}");
    }
}
