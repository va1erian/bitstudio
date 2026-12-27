//! Chapter 5 can be played to its end in every way: the Slag Road, Oster, the ride down into
//! its mine, and what becomes of the Cold Engine.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place, flag};
use super::chapter;

const GRELL: Place = Place(Area::House(23), 6, 7);
const MARN: Place = Place(Area::House(24), 6, 8);
const CINDER: Place = Place(Area::House(26), 6, 7);
const HOB: Place = Place(Area::House(29), 7, 9);
const RENT_WALL: Place = Place(Area::SlagRoad, 22, 9);
const VALVE: Place = Place(Area::Mine, 13, 33);
const ENGINE: Place = Place(Area::Mine, 30, 34);

/// A party strong enough for the engine, somewhere in the chapter.
fn in_chapter(opening: &str) -> Bot {
    chapter(&format!(
        "for i in 0..3 {{ hero.weapon[i] = Item::Spear; hero.armor[i] = Item::Plate; }}
        chapter = 3; {opening}"
    ))
}

/// The same with Red Marn in the mine.
fn in_the_mine(opening: &str) -> Bot {
    in_chapter(&format!(
        "set(Flag::MetGrell); set(Flag::MarnRides); set(Flag::MineSeen);
        trade_seats(); for i in 0..STATS {{ hero.stats[GUEST_SEAT * STATS + i] = MARN_SAYS[i]; }}
        ready(GUEST_SEAT); marn_catches_up(); {opening}"
    ))
}

/// From the pier to the infirmary, with Marn at the reins of the cart.
#[test]
fn a_party_can_turn_the_engine_off() {
    let mut bot = in_chapter("warp(Area::SlagRoad, 16, 22, Dir::Up);");
    bot.train();
    bot.act_at(RENT_WALL, Button::Up);
    bot.act_at(GRELL, Button::Up);
    assert!(bot.has(flag("MetGrell")), "Grell said nothing");
    bot.train();
    bot.act_at(MARN, Button::Right);
    assert!(bot.has(flag("MineSeen")), "the cart never arrives");
    assert_eq!(bot.state.party, 3, "somebody was lost on the way");
    bot.train();
    bot.visit(Place(Area::Mine, 34, 22));
    assert!(!bot.can_reach(34, 26), "the door of ice is open");
    while !bot.has(flag("ValveTurned")) {
        bot.act_at(VALVE, Button::Up);
    }
    bot.visit(Place(Area::Mine, 34, 22));
    assert!(bot.can_reach(34, 28), "the door of ice is shut for ever");
    while !bot.has(flag("EngineBeaten")) {
        bot.train();
        bot.act_at(ENGINE, Button::Up);
    }
    assert_eq!(bot.state.party, 3, "Finn did not come back");
    end_the_chapter(&mut bot);
}

/// Tells Grell, and goes back to the boat.
fn end_the_chapter(bot: &mut Bot) {
    bot.act_at(GRELL, Button::Up);
    assert!(bot.has(flag("OsterDone")), "Grell does not sign");
    bot.act_at(HOB, Button::Up);
    bot.act_at(CINDER, Button::Up);
    bot.visit(Place(Area::SlagRoad, 16, 22));
}

/// A lost fight in the mine ends beside the cart, with Marn.
#[test]
fn nobody_leaves_the_mine_without_the_engine() {
    let mut bot = in_the_mine("here = Area::Mine; run(wake_up);");
    bot.go_on();
    assert!(bot.is_at(Place(Area::Mine, 6, 9)), "{:?}", bot.state);
}
