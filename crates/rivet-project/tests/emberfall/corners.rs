//! Situations that the bot's way through the story does not meet.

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

/// The last fight was left with a blow at the third foe still ordered, and the
/// fallen hero is slower than the healer.
#[test]
fn a_hero_raised_in_a_round_waits_for_the_next() {
    let opening = "enter_area(Area::World, 14, 26, Dir::Down);
        foes.hp[2] = 10;
        orders.what[0] = Order::Fight;
        orders.target[0] = 2;
        hero.hp[0] = 0;
        hero.stats[Stat::Agility as i16] = 3;
        act.user = 1;
        battle(Group::Bandit);";
    let watch = "system watch when act.fight { log(act.user as i32); log(hero.hp[0] as i32); }";
    let mut machine = opens_with(Target::Pc, opening, watch);
    let mut raised = false;
    // Item, the herb, and from the healer up to the fallen.
    let mut keys = vec![Button::Down, Button::Down, Button::A, Button::A];
    keys.extend([Button::Up, Button::A]);
    for frame in 0..900 {
        let turn = (frame as usize).checked_sub(200).map(|f| (f / 10, f % 10));
        let button = turn.and_then(|(key, at)| keys.get(key).filter(|_| at < 3));
        if let [user, health] = step(machine.as_mut(), button.copied())[..] {
            raised |= health > 0;
            assert_eq!(user, 1, "the raised hero acts in frame {frame}");
        }
    }
    assert!(raised, "the herb raised nobody");
}

#[test]
fn a_lost_fight_ends_in_bed_without_a_flash() {
    let opening = "enter_area(Area::World, 14, 26, Dir::Down);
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
            assert_eq!(area, 2, "another place than the house is seen");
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

/// The leader appears beside somebody on the way to a cell, and speaks.
#[test]
fn people_who_are_spoken_to_stay_on_their_cells() {
    let watch = "resource spoken: i16 = 0;
        system meddle when view == View::Explore && !script.running && spoken < 5 {
            for (at: At, walk: Walk, Wander) {
                if walk.left == 8 && walk.dir != Dir::Left && !script.running {
                    leader[At].column = at.column - 1;
                    leader[At].row = at.row;
                    leader[Walk].dir = Dir::Right;
                    look_ahead();
                    if script.running { spoken += 1; }
                }
            }
        }
        system watch when view == View::Explore {
            let mut astray = 0;
            for (at: At, walk: Walk, Wander) {
                if walk.left == 0 && (at.x != at.column * 16 || at.y != at.row * 16) { astray += 1; }
            }
            log(spoken as i32);
            log(astray as i32);
        }";
    let opening = "enter_area(Area::Village, 14, 16, Dir::Up); lights_on();";
    let mut machine = opens_with(Target::Pc, opening, watch);
    for frame in 0..12_000 {
        let button = (frame % 12 < 3).then_some(Button::B);
        if let [spoken, astray] = step(machine.as_mut(), button)[..] {
            assert_eq!(astray, 0, "somebody is beside their cell in frame {frame}");
            if spoken == 5 {
                return;
            }
        }
    }
    panic!("nobody was met on the way");
}
