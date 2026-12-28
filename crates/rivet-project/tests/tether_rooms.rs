//! The rooms without pictures of `examples/tether` can be done on every machine, on time.

#[path = "tether/seen.rs"]
mod seen;
#[path = "tether/words.rs"]
mod words;

use std::ops::Range;
use std::path::Path;

use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};
use seen::wait_for;
use words::letters;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tether");
/// Buttons for each room, in the order of `ROOMS` in `src/rooms.rv`. The first frame is the
/// first in which the room is seen.
const RUNS: [&str; 19] = [
    include_str!("tether/rooms/weight.keys"),
    include_str!("tether/rooms/last.keys"),
    include_str!("tether/rooms/hands.keys"),
    include_str!("tether/rooms/bow.keys"),
    include_str!("tether/rooms/trolleys.keys"),
    include_str!("tether/rooms/kites.keys"),
    include_str!("tether/rooms/shaft.keys"),
    include_str!("tether/rooms/lamps.keys"),
    include_str!("tether/rooms/crates.keys"),
    include_str!("tether/rooms/tide.keys"),
    include_str!("tether/rooms/snare.keys"),
    include_str!("tether/rooms/rotten.keys"),
    include_str!("tether/rooms/wheel.keys"),
    include_str!("tether/rooms/scales.keys"),
    include_str!("tether/rooms/short.keys"),
    include_str!("tether/rooms/roofs.keys"),
    include_str!("tether/rooms/pull.keys"),
    include_str!("tether/rooms/thin.keys"),
    include_str!("tether/rooms/race.keys"),
];
/// Until the moon is out of sight, which takes the longest after the last button.
const AFTER: u32 = 260;
/// The room with a crate, and the frames of its run in which the robot pulls it and the camera
/// does not slow down yet.
const CRATES: usize = 8;
const PULLED: Range<u32> = 60..92;
/// The rooms are gone through in two halves, side by side: those before this one, and the rest.
const HALF: usize = 8;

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

/// Goes to a room of the list, counting from 0, and in.
fn choose(machine: &mut dyn Machine, room: usize) {
    open_list(machine);
    for _ in 0..room {
        press(machine, Button::Down);
    }
    go_in(machine);
}

/// Some rooms, one after the other. The way through one only works out if no frame is late.
fn does_rooms(target: Target, rooms: Range<usize>) {
    let mut machine = load(target);
    let machine = machine.as_mut();
    choose(machine, rooms.start);
    for room in rooms.clone() {
        if room > rooms.start {
            press(machine, Button::Down);
            go_in(machine);
        }
        let name = format!("{}, room {}", target.title(), room + 1);
        does_room(machine, &name, RUNS[room]);
        press(machine, Button::A);
        wait_for(machine, true);
        wait_for(machine, false);
    }
}

/// The column of the first orange pixel from the left below the counter and the words: the
/// hook, while the robot pulls something to the right.
fn hook_column(machine: &dyn Machine) -> i32 {
    let width = machine.size().0 as usize;
    let below = &machine.picture()[width * 64 * 4..];
    let orange =
        |pixel: &[u8; 4]| pixel[0] > 200 && (90..180).contains(&pixel[1]) && pixel[2] < 100;
    let columns = below.as_chunks::<4>().0.iter().enumerate();
    let found = columns
        .filter(|(_, pixel)| orange(pixel))
        .map(|(i, _)| i % width);
    found.min().expect("a hook") as i32
}

/// Buttons without a plan break no rule that the virtual machine checks, in any room.
fn plays_without_a_plan(rooms: Range<usize>) {
    let mut chance: u32 = 0x2545_F491;
    for room in rooms {
        let mut machine = load(Target::Pc);
        choose(machine.as_mut(), room);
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

/// Robot and crate go at one speed: the crate used to stand for two frames and then jump.
#[test]
fn a_crate_is_pulled_without_a_jerk() {
    let mut machine = load(Target::Pc);
    let machine = machine.as_mut();
    choose(machine, CRATES);
    let script = Script::parse(RUNS[CRATES]).expect("a script");
    let mut columns = Vec::new();
    for frame in 0..PULLED.end {
        machine.step(script.pads(frame)).expect("it runs");
        if frame >= PULLED.start {
            columns.push(hook_column(machine));
        }
    }
    // How much the speed on the screen changes from one frame to the next.
    let jerks = columns
        .windows(3)
        .map(|at| (at[2] - 2 * at[1] + at[0]).abs());
    assert!(jerks.max() <= Some(1), "the hook goes along {columns:?}");
}

#[test]
fn any_buttons_are_fine_in_the_first_rooms() {
    plays_without_a_plan(0..HALF);
}

#[test]
fn the_first_rooms_can_be_done_on_the_pc() {
    does_rooms(Target::Pc, 0..HALF);
}

#[test]
fn the_first_rooms_can_be_done_on_the_mega_drive() {
    does_rooms(Target::MegaDrive, 0..HALF);
}

#[test]
fn the_first_rooms_can_be_done_on_the_super_nintendo() {
    does_rooms(Target::Snes, 0..HALF);
}

#[test]
fn any_buttons_are_fine_in_the_other_rooms() {
    plays_without_a_plan(HALF..RUNS.len());
}

#[test]
fn the_other_rooms_can_be_done_on_the_pc() {
    does_rooms(Target::Pc, HALF..RUNS.len());
}

#[test]
fn the_other_rooms_can_be_done_on_the_mega_drive() {
    does_rooms(Target::MegaDrive, HALF..RUNS.len());
}

#[test]
fn the_other_rooms_can_be_done_on_the_super_nintendo() {
    does_rooms(Target::Snes, HALF..RUNS.len());
}
