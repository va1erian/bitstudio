//! The menu looks the same whenever it is opened. On the Mega Drive an interrupt that came at the
//! wrong moment once left a few wrong pixels in a letter.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::monkey::asked_for;
use super::opens_with;

/// The windows with the lines and the heroes, in pixels of the Mega Drive. The camp below them
/// moves.
const LEFT: usize = 32;
const WIDE: usize = 256;
const HIGH: usize = 88;

fn step(machine: &mut dyn Machine, button: Option<Button>, frames: usize) {
    let mut pad = Pad(0);
    button.into_iter().for_each(|button| pad.set(button, true));
    for _ in 0..frames {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
}

fn windows(machine: &dyn Machine) -> Vec<u8> {
    let width = machine.size().0 as usize;
    let lines = machine.picture().chunks(width * 4).take(HIGH);
    lines
        .flat_map(|line| &line[LEFT * 4..(LEFT + WIDE) * 4])
        .copied()
        .collect()
}

/// `EMBERFALL_CHANCE=dots:0:500` opens it 500 times instead of 8.
#[test]
fn the_menu_looks_the_same_at_any_time() {
    let times = asked_for("dots").map_or(8, |times| times.end);
    let opening =
        "party.gold = 90; set(Flag::MetElder); travel_to(Area::Village, 21, 20, Dir::Down);";
    let mut machine = opens_with(Target::MegaDrive, opening, "");
    step(machine.as_mut(), None, 300);
    // Whoever comes home is greeted.
    for _ in 0..4 {
        step(machine.as_mut(), Some(Button::B), 4);
        step(machine.as_mut(), None, 60);
    }
    let mut first = None;
    for time in 0..times {
        // Somebody walks a little, too, so that every time finds the village elsewhere.
        step(
            machine.as_mut(),
            [None, Some(Button::Left), Some(Button::Right)][time % 3],
            1 + time % 61,
        );
        step(machine.as_mut(), None, 20);
        step(machine.as_mut(), Some(Button::Start), 4);
        step(machine.as_mut(), None, 90);
        let now = windows(machine.as_ref());
        let before = first.get_or_insert_with(|| now.clone());
        let wrong = (0..WIDE * HIGH).find(|i| now[i * 4..][..4] != before[i * 4..][..4]);
        if let Some(at) = wrong {
            let (width, height) = machine.size();
            let png =
                rivet_machine::encode_png(width, height, machine.picture()).expect("a picture");
            let path = std::env::temp_dir().join(format!("menu{time}.png"));
            std::fs::write(&path, png).expect("a file");
            panic!(
                "time {time}: ({}, {}) in {path:?}",
                LEFT + at % WIDE,
                at / WIDE
            );
        }
        step(machine.as_mut(), Some(Button::B), 4);
        step(machine.as_mut(), None, 60);
    }
}
