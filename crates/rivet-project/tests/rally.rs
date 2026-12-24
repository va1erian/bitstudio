//! The race of rendered models keeps up with the display.

use rivet_machine::{Machine, Pad};
use rivet_project::{Project, Target};

/// Until the world is on the playfields and the cars are at their full speed.
const STARTING: u32 = 120;
/// More than once along the road, first with all cars close together.
const LAP: u32 = 720;

fn rally(target: Target) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rally");
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

/// The frames of a lap that showed the picture of the one before. The red car
/// goes fast enough to move the world by a pixel in every frame the game makes, so
/// these are the late ones.
fn repeated(target: Target) -> Vec<u32> {
    let mut machine = rally(target);
    let mut before = Vec::new();
    let mut repeated = Vec::new();
    for frame in 0..STARTING + LAP {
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
