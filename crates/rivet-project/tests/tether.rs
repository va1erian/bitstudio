//! The robot of `examples/tether` breaks the machine, on time, and nothing breaks the game.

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
/// Logs -1 for each bend of the cable that no solid holds.
const CHECK: &str = include_str!("tether/check.rv");
/// Makes small mistakes, and logs which are forgiven.
const FORGIVES: &str = include_str!("tether/forgives.rv");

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
    let mut machine = Copy::new("pc", &[]).load(Target::Pc);
    saves_the_world(machine.as_mut(), Target::Pc);
}

#[test]
fn it_ends_on_the_mega_drive() {
    let mut machine = Copy::new("mega_drive", &[]).load(Target::MegaDrive);
    saves_the_world(machine.as_mut(), Target::MegaDrive);
}

#[test]
fn it_ends_on_the_super_nintendo() {
    let mut machine = Copy::new("super_nintendo", &[]).load(Target::Snes);
    saves_the_world(machine.as_mut(), Target::Snes);
}

/// The way to the machine and the words after it, written down from power on, end as they did
/// when they are played again, and the list has the time in it that the game took.
#[test]
fn a_recorded_run_can_be_played_again() {
    let game = Copy::new("recorded", &[]);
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

/// Buttons without a plan break no rule that the virtual machine checks, in any section, and
/// the cable lets go of a corner when it swings back.
#[test]
fn any_buttons_are_fine() {
    let game = Copy::new("check", &[("check.rv", CHECK)]);
    let mut chance: u32 = 0x2545_F491;
    for section in 0..=MACHINE {
        let mut machine = game.load(Target::Pc);
        let back = section % 2 == 1;
        open_section(machine.as_mut(), section, back);
        let mut pad = Pad(0);
        for frame in 0..2400 {
            if frame % 12 == 0 {
                chance ^= chance << 13;
                chance ^= chance >> 17;
                chance ^= chance << 5;
                // Mostly onwards, and mostly with the hook out.
                pad.set(Button::Right, (chance & 3 != 0) != back);
                pad.set(Button::Left, (chance & 3 == 0) != back);
                pad.set(Button::B, chance >> 4 & 3 != 0);
                pad.set(Button::A, chance >> 8 & 3 == 0);
                pad.set(Button::Up, chance >> 12 & 3 == 0);
                pad.set(Button::Down, chance >> 16 & 7 == 0);
            }
            let step = machine.step([pad, Pad(0)]);
            step.unwrap_or_else(|why| panic!("section {section}, frame {frame}: {why}"));
            let said = machine.take_log();
            let bent = said.iter().find(|line| *line == "-1");
            assert_eq!(bent, None, "in section {section}, frame {frame}");
        }
    }
}

/// The robot gets around corners that it just misses, and buttons may come a few frames
/// early or late.
#[test]
fn small_mistakes_are_forgiven() {
    let mut machine = Copy::new("forgives", &[("forgives.rv", FORGIVES)]).load(Target::Pc);
    begin(machine.as_mut());
    assert_eq!(machine.take_log(), ["1", "2"].repeat(5));

    let mut pad = Pad(0);
    pad.set(Button::Down, true);
    machine.step([pad, Pad(0)]).expect("it runs");
    pad = Pad(0);
    pad.set(Button::B, true);
    for _ in 0..10 {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
    assert!(!machine.take_log().is_empty(), "the hook is not thrown");
}
