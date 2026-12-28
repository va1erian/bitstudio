//! Chapter 5 can be played to its end in every way: the Slag Road, Oster, the ride down into
//! its mine, and what becomes of the Cold Engine.

use rivet_machine::Button;

use super::bot::{self, Area, Bot, Place, flag};
use super::chapter;

const GRELL: Place = Place(Area::House(23), 6, 7);
const MARN: Place = Place(Area::House(24), 6, 7);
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

#[test]
fn oster_can_be_the_first_city() {
    turns_the_engine_off("warp(Area::SlagRoad, 16, 22, Dir::Up);");
}

/// After Brightholm the engine is stronger, and the party too: it has what `design/gameplay.md`
/// counts for chapter 5, and the pike that lies in the mine.
#[test]
fn oster_can_be_the_second_city() {
    turns_the_engine_off(
        "set(Flag::MetKeeper); chapter = 4; for i in 0..3 { hero.xp[i] += 1390; }
        hero.weapon[0] = Item::Pike;
        warp(Area::SlagRoad, 16, 22, Dir::Up);",
    );
}

/// From the pier to the infirmary, with Marn at the reins of the cart, and to Grell.
fn turns_the_engine_off(opening: &str) {
    let mut bot = in_chapter(opening);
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
    bot.visit(Place(Area::House(25), 6, 10));
    bot.tap(Button::Down);
    bot.go_on();
    assert!(!bot.has(flag("FinnDressed")), "he goes out in his shirt");
    bot.dress_finn();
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

/// Before Master Grell, after the fight.
fn before_grell(mind: i32, broken: bool) -> Bot {
    let what = if broken { "EngineBroken" } else { "EngineLow" };
    in_chapter(&format!(
        "set(Flag::OsterSeen); set(Flag::MetGrell); set(Flag::MarnRides); set(Flag::EngineBeaten); set(Flag::{what});
        for i in 0..3 {{ hero.stats[i * STATS + Stat::Mind as i16] = {mind}; }}
        owe(Debt::Rent); owe(Debt::Mat);
        enter_area(Area::Oster, 6, 11, Dir::Up);"
    ))
}

#[test]
fn the_engine_may_be_broken() {
    end_the_chapter(&mut before_grell(11, true));
}

/// With good arguments, and with none at all.
#[test]
fn the_engine_may_run_on() {
    end_the_chapter(&mut before_grell(18, false));
    end_the_chapter(&mut before_grell(3, false));
}

/// The boat goes to Oster once the party has heard of the cities, and home again.
#[test]
fn a_party_can_sail_to_the_slag_road() {
    let mut bot = chapter(
        "set(Flag::HasBoat); set(Flag::TamHired); set(Flag::SeenFrostmark); set(Flag::HeardOfCities);
        enter_area(Area::Landing, 16, 17, Dir::Up);",
    );
    bot.sail(bot::PIER, Button::Right, Area::SlagRoad);
    assert!(bot.has(flag("SlagSeen")), "the boat went elsewhere");
    bot.visit(Place(Area::Oster, 19, 36));
    bot.act_at(Place(Area::SlagRoad, 16, 23), Button::Right);
    assert!(bot.is_at(Place(Area::Landing, 16, 19)), "the boat stays");
}
