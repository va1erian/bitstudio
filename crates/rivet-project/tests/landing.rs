//! `examples/hard_landing` on the consoles: what is shown behind the title, and the way from the
//! title into the first place. That every place can be left and every ruler beaten has tests in
//! Rivet, in `examples/hard_landing/tests`.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/hard_landing");
/// How long the title waits for somebody, and what the game shows of itself then.
const WAITING: u32 = 1300;
const SHOWN: u32 = 900;
/// More than the scenes before the first place take if A is pressed all the time.
const SCENES: u32 = 900;
/// Pictures are compared this many frames apart.
const STEP: u32 = 30;

fn start(target: Target) -> Box<dyn Machine> {
    let project = Project::open(GAME).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

fn run(machine: &mut dyn Machine, frames: u32, pad: impl Fn(u32) -> Pad) {
    for frame in 0..frames {
        machine.step([pad(frame), Pad(0)]).expect("it runs");
    }
}

fn held(button: Button) -> Pad {
    Pad(button as u32)
}

/// Pressed every 16 frames.
fn again(button: Button, frame: u32) -> Pad {
    if frame % 16 < 8 { Pad(0) } else { held(button) }
}

/// How many pixels of two pictures differ.
fn differ(one: &[u8], other: &[u8]) -> usize {
    let (one, other) = (one.as_chunks::<4>().0, other.as_chunks::<4>().0);
    one.iter().zip(other).filter(|(a, b)| a != b).count()
}

/// Somebody runs through a place: the picture is never the same for long.
fn goes_on(machine: &mut dyn Machine, frames: u32, pad: impl Fn(u32) -> Pad, target: Target) {
    for step in 0..frames / STEP {
        let before = machine.picture().to_vec();
        run(machine, STEP, |frame| pad(step * STEP + frame));
        let pixels = differ(&before, machine.picture());
        let part = step * STEP;
        assert!(pixels > 100, "{}: still in frame {part}", target.title());
    }
}

fn shows_itself(target: Target) {
    let mut machine = start(target);
    run(machine.as_mut(), WAITING, |_| Pad(0));
    goes_on(machine.as_mut(), SHOWN, |_| Pad(0), target);
}

fn begins(target: Target) {
    let mut machine = start(target);
    run(machine.as_mut(), 240, |_| Pad(0));
    run(machine.as_mut(), 16, |f| again(Button::Start, f));
    run(machine.as_mut(), SCENES, |f| again(Button::A, f));
    goes_on(machine.as_mut(), 300, |_| held(Button::Right), target);
}

#[test]
fn the_mega_drive_shows_it_behind_the_title() {
    shows_itself(Target::MegaDrive);
}

#[test]
fn the_super_nintendo_shows_it_behind_the_title() {
    shows_itself(Target::Snes);
}

#[test]
fn it_begins_on_the_mega_drive() {
    begins(Target::MegaDrive);
}

#[test]
fn it_begins_on_the_super_nintendo() {
    begins(Target::Snes);
}
