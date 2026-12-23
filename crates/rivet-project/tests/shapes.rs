//! The demo of solids made of balls keeps up with the display.

use rivet_machine::{Machine, Pad};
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
