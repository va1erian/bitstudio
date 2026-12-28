//! A lost fight, which the bot's way through the story does not meet, as it is seen.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::{is_dark, opens_with};

/// One frame; returns the numbers that were logged in it.
fn step(machine: &mut dyn Machine, button: Option<Button>) -> Vec<i32> {
    let mut pad = Pad(0);
    if let Some(button) = button {
        pad.set(button, true);
    }
    machine.step([pad, Pad(0)]).expect("it runs");
    machine.take_audio(&mut Vec::new());
    let lines = machine.take_log();
    let number = |line: String| line.parse().expect("a number");
    lines.into_iter().map(number).collect()
}

#[test]
fn a_lost_fight_ends_in_bed_without_a_flash() {
    let opening = "enter_area(Area::GateRoad, 24, 25, Dir::Down);
        party.gold = 50;
        hero.hp[0] = 1;
        hero.hp[1] = 1;
        battle(Group::Wyrm);";
    let watch = "system watch { log(standing() as i32); log(here as i32); log(party.gold); }";
    let mut machine = opens_with(Target::Pc, opening, watch);
    let (mut fought, mut lost) = (false, false);
    let (mut dark, mut lit, mut awake) = (false, true, 0);
    for frame in 0..6000 {
        let button = (frame % 12 < 3).then_some(Button::A);
        let [standing, area, gold] = step(machine.as_mut(), button)[..] else {
            continue;
        };
        fought |= standing > 0;
        lost |= fought && standing == 0;
        // Scripts run after this log, so it belongs to the picture before.
        if dark && lit {
            assert_eq!(area, 1, "another place than the house is seen");
            assert_eq!(gold, 25);
            awake += 1;
        }
        lit = !is_dark(machine.as_ref());
        dark |= lost && !lit;
        if awake == 60 {
            return;
        }
    }
    panic!("nobody woke up");
}
