//! What makes it easier, for whoever finds it: a second player, and lights caught from behind.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::debts::numbers;
use super::opens_with;

/// Orders for two heroes: which seat is asked, and at the end -1 and whether both guard.
const ORDERS: &str = "party.size = 2; begin_fight(Group::Meadow); enter_battle(Group::Meadow);
    give_orders(); log(-1);
    log((orders.what[0] == Order::Guard && orders.what[1] == Order::Guard) as i32); wait(30000);";
const WATCH: &str = "system watch { if view == View::Fight { log(second_player_too as i32); } }";

/// Runs a fight in which each player presses only while their own hero is asked, and chooses
/// the order below `Fight`, `Magic` and `Item`.
fn orders_of(second: usize) -> i32 {
    let mut pc = opens_with(Target::Pc, ORDERS, WATCH);
    let (mut asked, mut done) = (0, false);
    for frame in 0..4000 {
        let mut pad = Pad(0);
        // Guard is at the top of the second column.
        pad.set(Button::Right, frame % 40 < 36 && frame % 4 == 0);
        pad.set(Button::A, frame % 40 == 38);
        let mut pads = [Pad(0); 2];
        pads[if asked == 1 { second } else { 0 }] = pad;
        pc.step_unseen(pads).expect("it runs");
        for line in pc.take_log() {
            let told = line.parse().expect("a number");
            if done {
                return told;
            }
            done = told == -1;
            asked = told;
        }
    }
    panic!("nobody has given all orders");
}

#[test]
fn a_second_player_orders_the_second_hero() {
    assert_eq!(orders_of(1), 1);
}

#[test]
fn one_player_is_enough() {
    assert_eq!(orders_of(0), 1);
}

/// What comes of pressing Run again and again: whether a hero after the first is asked before
/// all orders are given, and who of the three runs then. The second of them has fallen.
fn after_run(group: &str) -> (bool, Vec<i32>) {
    let script = format!(
        "party.size = 3; ready(2); begin_fight(Group::{group}); enter_battle(Group::{group});
        orders.what[1] = Order::Guard; hero.hp[1] = 0;
        give_orders(); log(-1);
        for i in 0..3 {{ log((orders.what[i] == Order::Run) as i32); }} wait(30000);"
    );
    let mut pc = opens_with(Target::Pc, &script, WATCH);
    let mut told = Vec::new();
    for frame in 0..4000 {
        let mut pad = Pad(0);
        // Run is below Guard, at the top of the second column.
        pad.set(Button::Right, frame % 40 < 28 && frame % 4 == 0);
        pad.set(Button::Down, frame % 40 == 32);
        pad.set(Button::A, frame % 40 == 38);
        pc.step_unseen([pad, Pad(0)]).expect("it runs");
        told.extend(
            pc.take_log()
                .iter()
                .map(|line| line.parse::<i32>().expect("a number")),
        );
    }
    let end = told
        .iter()
        .position(|said| *said == -1)
        .expect("all orders");
    (told[..end].contains(&1), told[end + 1..][..3].to_vec())
}

/// Whoever comes after the one who runs is not asked, and runs too. The fallen do nothing.
#[test]
fn one_says_to_run_for_all() {
    assert_eq!(after_run("Meadow"), (false, vec![1, 0, 1]));
}

/// No turn is lost with a run from somebody whom nobody gets away from: the same hero is
/// asked again, and then the next one.
#[test]
fn nobody_orders_a_run_that_leads_nowhere() {
    assert_eq!(after_run("Wyrm"), (true, vec![0, 0, 0]));
}

/// Foes that are caught from behind do not act in the first round, and then as always. One
/// round may see all of them miss, so they get a few.
#[test]
fn whoever_comes_from_behind_begins() {
    let is_hurt_at_once = |behind: bool| {
        let script = format!(
            "for i in 0..2 {{ hero.hp[i] = 900; hero.most_hp[i] = 900; }}
            caught_from_behind = {behind}; begin_fight(Group::Tundra); enter_battle(Group::Tundra);
            for i in 0..2 {{ orders.what[i] = Order::Guard; }}
            play_round(); log(((hero.hp[0] + hero.hp[1]) < 1800) as i32);
            for round in 0..4 {{ play_round(); }}
            log(((hero.hp[0] + hero.hp[1]) < 1800) as i32);"
        );
        numbers(&script, 2)
    };
    assert_eq!(is_hurt_at_once(true), [0, 1]);
    assert_eq!(is_hurt_at_once(false), [1, 1]);
}

/// The hand begins at whoever needs it, and at the healer if nobody does. Items also wake the
/// fallen, and the menu spends nothing on the healthy.
#[test]
fn the_hand_begins_at_whoever_needs_it() {
    let script = "party.size = 3;
        for i in 0..3 { hero.most_hp[i] = 30; hero.hp[i] = 30; hero.most_mp[i] = 9; hero.mp[i] = 9; }
        log(most_hurt(1) as i32);
        hero.hp[2] = 20; hero.hp[1] = 25; hero.mp[0] = 1;
        log(most_hurt(1) as i32); log(first_for_item(Item::Herb, 1) as i32);
        log(first_for_item(Item::Dew, 1) as i32);
        log(is_wasted(Item::Herb, 0) as i32); log(is_wasted(Item::Dew, 0) as i32);
        hero.hp[0] = 0;
        log(most_hurt(1) as i32); log(first_for_item(Item::Herb, 1) as i32);";
    assert_eq!(numbers(script, 8), [1, 2, 2, 0, 1, 0, 2, 0]);
}

/// A number that does not fit into the rest of a line goes to the next one, as a word does.
#[test]
fn a_number_stays_in_its_window() {
    let script = "open_box(); pen.fast = true; pen.x = pen.right * 8 - 10;
        write_number(300); log((pen.x < pen.left * 8 + 30) as i32); log((pen.y > pen.top) as i32);";
    assert_eq!(numbers(script, 2), [1, 1]);
}

/// The hand begins at whoever would find a trial easiest, and nobody helps who is not there.
#[test]
fn a_trial_begins_at_whoever_is_best_and_there() {
    let script =
        "party.size = 3; for i in 0..3 { hero.stats[i * STATS + Stat::Might as i16] = 5 + i * 5; }
        trial(Stat::Might, \"Lift it\"); log(trial_now.who as i32);
        alone = 0; trial(Stat::Might, \"Lift it\"); log(trial_now.who as i32);";
    assert_eq!(numbers(script, 2), [2, 0]);
}

/// Who can buy a level is said once, when the last experience made up its price.
#[test]
fn a_new_level_is_told_once() {
    let script = "hero.xp[0] = level_price(0) + 3;
        log(has_just_enough(0, 4) as i32); log(has_just_enough(0, 3) as i32);
        hero.xp[0] = level_price(0) - 1; log(has_just_enough(0, 100) as i32);";
    assert_eq!(numbers(script, 3), [1, 0, 0]);
}

/// The hand on the map of the world begins where the notebook sends the party.
#[test]
fn a_voyage_begins_at_the_aim() {
    let script = "clear_goals(); add_goal(Area::FrozenPier, \"\"); add_goal(Area::GlassRoad, \"\"); add_goal(Area::SlagRoad, \"\");
        log(nearest_goal() as i32); aimed = Area::Mine as i16; log(nearest_goal() as i32);
        aimed = Area::Brightholm as i16; log(nearest_goal() as i32); aimed = Area::Village as i16; log(nearest_goal() as i32);";
    assert_eq!(numbers(script, 4), [0, 2, 1, 0]);
}
