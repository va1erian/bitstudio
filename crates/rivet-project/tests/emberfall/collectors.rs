//! The Collectors on the roads: they ask for an ember, and keep their word either way.

use rivet_machine::Button;

use super::bot::{Area, Place};
use super::chapter;
use super::debts::numbers;

const BEFORE: &str = "set(Flag::MetKeeper); set(Flag::SeenFrostmark);
    enter_area(Area::FrozenPier, 26, 12, Dir::Left);";

/// Whoever has an ember to spare walks on without a fight.
#[test]
fn a_collector_lets_pass_who_hands_over_an_ember() {
    let mut bot = chapter(BEFORE);
    bot.visit(Place(Area::FrozenPier, 23, 12));
    bot.visit(Place(Area::FrozenPier, 15, 12));
    assert!(bot.can_reach(22, 12), "he is still there");
}

/// Before the flames were spoken of nobody asks, and whoever leaves comes across him again.
#[test]
fn nobody_collects_before_oona_has_told_of_it() {
    let mut bot =
        chapter("set(Flag::SeenFrostmark); enter_area(Area::FrozenPier, 26, 12, Dir::Left);");
    bot.go_on();
    assert!(bot.can_reach(22, 12), "somebody stands there");
}

#[test]
fn an_ember_costs_the_next_fight_one() {
    let told = numbers(
        "hand_over_an_ember(); open_pool(); log(embers.pool as i32);
        hand_over_an_ember(); hand_over_an_ember(); hand_over_an_ember(); open_pool();
        log(embers.pool as i32); log(receipts as i32);",
        3,
    );
    assert_eq!(told, [0, -3, 4]);
}

/// Ilka goes home, and is on another road later.
#[test]
fn ilka_goes_whatever_one_says() {
    let mut bot = chapter(
        "set(Flag::MetKeeper); set(Flag::HeardOfCities);
        enter_area(Area::Lake, 13, 9, Dir::Right);",
    );
    bot.act_at(Place(Area::Lake, 14, 9), Button::Right);
    assert!(bot.has(super::bot::flag("IlkaOnce")));
    assert!(bot.can_reach(15, 9), "she is still there");
}
