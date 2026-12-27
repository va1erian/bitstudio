//! The rooms without pictures of `examples/tether` can be done on every machine, on time.

#[path = "tether/seen.rs"]
mod seen;

use std::path::Path;

use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};
use seen::{letters, wait_for};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tether");
/// Buttons for each room, in the order of `ROOMS` in `src/rooms.rv`. The first frame is the
/// first in which the room is seen.
const RUNS: [&str; 8] = [
    include_str!("tether/rooms/weight.keys"),
    include_str!("tether/rooms/last.keys"),
    include_str!("tether/rooms/hands.keys"),
    include_str!("tether/rooms/bow.keys"),
    include_str!("tether/rooms/trolleys.keys"),
    include_str!("tether/rooms/kites.keys"),
    include_str!("tether/rooms/shaft.keys"),
    include_str!("tether/rooms/lamps.keys"),
];
/// Until the moon is out of sight, which takes the longest after the last button.
const AFTER: u32 = 260;

fn press(machine: &mut dyn Machine, button: Button) {
    let mut pad = Pad(0);
    pad.set(button, true);
    for frame in 0..12 {
        let now = if frame < 6 { Pad(0) } else { pad };
        machine.step([now, Pad(0)]).expect("it runs");
    }
}

fn load(target: Target) -> Box<dyn Machine> {
    let project = Project::open(Path::new(ROOT)).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

/// From power on to the list of the rooms.
fn open_list(machine: &mut dyn Machine) {
    wait_for(machine, true);
    wait_for(machine, false);
    for _ in 0..20 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    press(machine, Button::C);
    wait_for(machine, true);
    wait_for(machine, false);
}

/// From the list into the room that is chosen.
fn go_in(machine: &mut dyn Machine) {
    press(machine, Button::A);
    wait_for(machine, true);
    wait_for(machine, false);
}

/// Goes through one room, and expects the time it took on the screen.
fn does_room(machine: &mut dyn Machine, name: &str, run: &str) {
    let script = Script::parse(run).expect("a script");
    let last = run.lines().last().and_then(|line| line.split(' ').next());
    let end: u32 = last.and_then(|frame| frame.parse().ok()).expect("a frame");
    for frame in 0..end - 10 {
        machine.step(script.pads(frame)).expect("it runs");
    }
    let before = letters(machine);
    for frame in end - 10..end + AFTER {
        machine.step(script.pads(frame)).expect("it runs");
    }
    let after = letters(machine);
    assert!(
        after > before + 150,
        "{name}: {before} white pixels, then {after}"
    );
}

/// All rooms, one after the other. The way through one only works out if no frame is late.
fn does_every_room(target: Target) {
    let mut machine = load(target);
    let machine = machine.as_mut();
    open_list(machine);
    for (room, run) in RUNS.iter().enumerate() {
        if room > 0 {
            press(machine, Button::Down);
        }
        go_in(machine);
        does_room(
            machine,
            &format!("{}, room {}", target.title(), room + 1),
            run,
        );
        press(machine, Button::A);
        wait_for(machine, true);
        wait_for(machine, false);
    }
}

/// Buttons without a plan break no rule that the virtual machine checks, in any room.
#[test]
fn any_buttons_are_fine_in_the_rooms() {
    let mut chance: u32 = 0x2545_F491;
    for room in 0..RUNS.len() {
        let mut machine = load(Target::Pc);
        open_list(machine.as_mut());
        for _ in 0..room {
            press(machine.as_mut(), Button::Down);
        }
        go_in(machine.as_mut());
        let mut pad = Pad(0);
        for frame in 0..3600 {
            if frame % 12 == 0 {
                chance ^= chance << 13;
                chance ^= chance >> 17;
                chance ^= chance << 5;
                pad.set(Button::Right, chance & 3 > 1);
                pad.set(Button::Left, chance & 3 == 0);
                pad.set(Button::B, chance >> 4 & 3 != 0);
                pad.set(Button::A, chance >> 8 & 3 == 0);
                pad.set(Button::Up, chance >> 12 & 3 == 0);
                pad.set(Button::Down, chance >> 16 & 3 == 0);
                pad.set(Button::C, chance >> 20 & 3 == 0);
            }
            let step = machine.step([pad, Pad(0)]);
            step.unwrap_or_else(|why| panic!("room {}, frame {frame}: {why}", room + 1));
        }
    }
}

#[test]
fn every_room_can_be_done_on_the_pc() {
    does_every_room(Target::Pc);
}

#[test]
fn every_room_can_be_done_on_the_mega_drive() {
    does_every_room(Target::MegaDrive);
}

#[test]
fn every_room_can_be_done_on_the_super_nintendo() {
    does_every_room(Target::Snes);
}
