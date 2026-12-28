//! The robot of `examples/tether` breaks the machine, on time. What needs neither a picture nor a
//! console has tests in Rivet, in `examples/tether/tests`.

#[path = "tether/copy.rs"]
mod copy;
#[path = "tether/seen.rs"]
mod seen;
#[path = "tether/words.rs"]
mod words;

use std::fs;

use copy::{Copy, open_section, press};
use rivet_machine::record::Recorder;
use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;
use seen::wait_for;
use words::letters;

/// Buttons from the first frame in which its last section is seen, up to the hook in the
/// machine at its end. It only gets there if no frame comes late: the robot would then
/// be elsewhere when a button is pressed.
const RUN: &str = include_str!("tether/run.keys");
/// Until the machine is broken and the words are written.
const ENDING: u32 = 160;
const NONE: [Pad; 2] = [Pad(0); 2];

/// The section with the machine, which is the last one.
const MACHINE: usize = 8;

/// From power on to the first picture of the last section.
fn begin(machine: &mut dyn Machine) {
    open_section(machine, MACHINE, false);
}

fn saves_the_world(machine: &mut dyn Machine, target: Target) {
    begin(machine);
    let script = Script::parse(RUN).expect("a script");
    let last = RUN.lines().last().expect("an entry");
    let end = last.split(' ').next().and_then(|frame| frame.parse().ok());
    let end: u32 = end.expect("a frame");
    for frame in 0..end {
        machine.step(script.pads(frame)).expect("it runs");
    }
    let before = letters(machine);
    for _ in 0..ENDING {
        machine.step(NONE).expect("it runs");
    }
    let after = letters(machine);
    assert!(
        after > before + 600,
        "{}: {before} white pixels, then {after}",
        target.title()
    );
}

#[test]
fn it_ends_on_the_pc() {
    let mut machine = Copy::new("pc").load(Target::Pc);
    saves_the_world(machine.as_mut(), Target::Pc);
}

#[test]
fn it_ends_on_the_mega_drive() {
    let mut machine = Copy::new("mega_drive").load(Target::MegaDrive);
    saves_the_world(machine.as_mut(), Target::MegaDrive);
}

#[test]
fn it_ends_on_the_super_nintendo() {
    let mut machine = Copy::new("super_nintendo").load(Target::Snes);
    saves_the_world(machine.as_mut(), Target::Snes);
}

/// The way to the machine and the words after it, written down from power on, end as they did
/// when they are played again, and the list has the time in it that the game took.
#[test]
fn a_recorded_run_can_be_played_again() {
    let game = Copy::new("recorded");
    let path = std::env::temp_dir().join(format!("rivet-tether-{}.keys", std::process::id()));
    let _ = fs::remove_file(&path);
    let mut played = Recorder::new(game.load(Target::Pc), &path);
    saves_the_world(&mut played, Target::Pc);
    // Past the last words, and past the scene that follows, to the time.
    for _ in 0..2 {
        press(&mut played, Button::Start);
        wait_for(&mut played, true);
        wait_for(&mut played, false);
    }
    let said = played.take_log();
    let picture = played.picture().to_vec();
    played.reset();

    let list = fs::read_to_string(&path).expect("a list");
    fs::remove_file(&path).expect("the list is there");
    let last = list.lines().last().expect("an entry");
    let frames = last.split(' ').nth(1).and_then(|frame| frame.parse().ok());
    let script = Script::parse(&list).expect("a script");
    let mut machine = game.load(Target::Pc);
    for frame in 0..frames.expect("the length") {
        machine.step(script.pads(frame)).expect("it runs");
    }
    assert!(machine.picture() == picture, "another picture");
    assert_eq!(machine.take_log(), said);
    assert_eq!(said.len(), 1, "the frames under way");
    assert!(list.contains(&format!(": {}\n", said[0])), "{list}");
}
