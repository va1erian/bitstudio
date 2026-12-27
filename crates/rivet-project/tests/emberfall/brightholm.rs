//! Chapter 4 can be played to its end in every way, and no floor of the house of the lamp
//! can keep anybody.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{self, Area, Bot, Place, flag};
use super::{chapter, opens_with};

const ORSOLA: Place = Place(Area::Parlour(16), 6, 7);
const ARCHIVE: Place = Place(Area::Parlour(19), 6, 7);
const LAMPLIGHTER: Place = Place(Area::LampHouse, 8, 6);
const ORSOLA_AT_THE_LAMP: Place = Place(Area::LampHouse, 9, 13);
/// What the coat hangs on, and the mirrors in the middle and in the west below the lamp.
const COAT: Place = Place(Area::LampHouse, 7, 9);
const MIDDLE_MIRROR: Place = Place(Area::LampHouse, 7, 12);
const WEST_MIRROR: Place = Place(Area::LampHouse, 1, 9);

/// Turns the mirror in a cell, from below.
fn turn(bot: &mut Bot, x: i32, y: i32) {
    bot.act_at(Place(Area::LampHouse, x, y + 1), Button::Up);
}

/// From the pier to the lamplighter, by turning every mirror that has to be turned.
#[test]
fn a_party_can_climb_to_the_great_lamp() {
    let mut bot = chapter(
        "for i in 0..3 { hero.weapon[i] = Item::Spear; hero.armor[i] = Item::MirrorMail; }
        chapter = 3; warp(Area::GlassRoad, 16, 25, Dir::Up);",
    );
    bot.train();
    bot.visit(Place(Area::Brightholm, 19, 40));
    assert!(bot.has(flag("BrightSeen")), "nobody noticed the city");
    // Without a word to Orsola the rope stays across the door.
    bot.visit(Place(Area::Brightholm, 19, 11));
    bot.tap(Button::Up);
    bot.wait(20);
    bot.go_on();
    assert_eq!(bot.cell(), (19, 11), "the house of the lamp is open to all");
    bot.act_at(ORSOLA, Button::Up);
    assert!(bot.has(flag("MetOrsola")), "Orsola said nothing");
    bot.act_at(Place(Area::Brightholm, 13, 41), Button::Up);
    assert!(bot.has(flag("MirrorTurned")), "the old mirror is stuck");

    bot.visit(Place(Area::LampHouse, 7, 66));
    assert!(!bot.can_reach(10, 58), "the first door is open");
    turn(&mut bot, 3, 65);
    assert!(bot.has(flag("LampFloor1")), "the first floor is dark");
    turn(&mut bot, 12, 54);
    bot.act_at(Place(Area::LampHouse, 6, 56), Button::Left);
    assert!(
        bot.has(flag("ChestLamp")),
        "the chest does not open for light"
    );
    assert!(!bot.can_reach(7, 46), "the second door is open");
    turn(&mut bot, 4, 54);
    assert!(bot.has(flag("LampFloor2")), "the second floor is dark");
    turn(&mut bot, 7, 43);
    assert!(!bot.has(flag("LampFloor3")), "one eye is enough");
    turn(&mut bot, 2, 39);
    bot.visit(Place(Area::LampHouse, 7, 41));
    assert!(bot.has(flag("LampFloor3")), "the third floor is dark");

    // The straight ray opens the fourth door, and whoever goes there shuts it.
    bot.visit(Place(Area::LampHouse, 8, 28));
    assert!(
        bot.can_reach(8, 22),
        "the fourth door is shut from the start"
    );
    bot.visit(Place(Area::LampHouse, 8, 26));
    assert!(!bot.can_reach(8, 22), "nobody throws a shadow");
    for (x, y) in [(3, 26), (1, 26), (1, 31), (13, 31)] {
        turn(&mut bot, x, y);
    }
    bot.visit(Place(Area::LampHouse, 8, 27));
    bot.visit(Place(Area::LampHouse, 8, 20));
    assert!(bot.has(flag("LampFloor4")), "the fourth floor is dark");
    bot.fight_at(LAMPLIGHTER, flag("LampBeaten"));
}

/// The boat goes to Brightholm once Oona has told of it, and back.
#[test]
fn a_party_can_sail_to_the_glass_road() {
    let mut bot = chapter(
        "set(Flag::HasBoat); set(Flag::TamHired); set(Flag::SeenFrostmark); set(Flag::HeardOfCities);
        enter_area(Area::Landing, 16, 17, Dir::Up);",
    );
    bot.sail(bot::PIER, Button::Right, Area::GlassRoad);
    assert!(bot.can_reach(15, 1), "no way from the pier to the city");
    bot.visit(Place(Area::Brightholm, 19, 40));
    bot.act_at(Place(Area::GlassRoad, 16, 27), Button::Right);
    assert!(bot.is_at(Place(Area::Landing, 16, 19)), "the boat stays");
}

/// The party after the fight, on the roof.
fn below_the_lamp() -> Bot {
    chapter(
        "set(Flag::RoadSeen); set(Flag::BrightSeen); set(Flag::MetOrsola); set(Flag::LampSeen);
        set(Flag::LampFloor1); set(Flag::LampFloor2); set(Flag::LampFloor3); set(Flag::LampFloor4);
        set(Flag::LampBeaten); set(Flag::OrsolaUp); chapter = 4;
        enter_area(Area::LampHouse, 8, 13, Dir::Up);",
    )
}

/// Settles it, and goes down for the map and the letter.
fn end_the_chapter(bot: &mut Bot, upper: bool, lower: bool) {
    bot.act_at(ORSOLA_AT_THE_LAMP, Button::Up);
    assert!(
        bot.has(flag("LightChosen")),
        "Orsola does not see the light"
    );
    assert_eq!(
        (bot.has(flag("LightUpper")), bot.has(flag("LightLower"))),
        (upper, lower),
        "the light goes elsewhere"
    );
    bot.act_at(ARCHIVE, Button::Up);
    assert!(bot.has(flag("MapSeen")), "the archive has no map");
    bot.visit(Place(Area::Brightholm, 31, 30));
    assert!(bot.has(flag("LetterRead")), "there was no letter");
    // The way back to the boat stays open.
    bot.visit(Place(Area::GlassRoad, 16, 26));
}

#[test]
fn the_light_may_stay_as_it_was() {
    end_the_chapter(&mut below_the_lamp(), true, false);
}

#[test]
fn the_light_may_go_to_the_hospital() {
    let mut bot = below_the_lamp();
    bot.act_at(MIDDLE_MIRROR, Button::Up);
    end_the_chapter(&mut bot, false, true);
}

#[test]
fn the_light_may_go_to_both() {
    let mut bot = below_the_lamp();
    bot.act_at(COAT, Button::Up);
    bot.act_at(WEST_MIRROR, Button::Up);
    end_the_chapter(&mut bot, true, true);
}

/// Tries all ways in which the mirrors of each floor can stand, and logs in how many of them
/// the light reaches every eye of the door: of the shadows' floor, while the party is on the
/// bridge, and of the roof with the coat and without.
const TRY_ALL: &str = "
    let mut tried: [i16; 6] = [0; 6];
    fn find_mirrors(floor: i16) -> i16 {
        let mut count = 0;
        for i in 0..FLOOR_CELLS {
            let what = glass[floor * FLOOR_CELLS + i];
            if what != Glass::Nothing && what != Glass::Eye { tried[count] = floor * FLOOR_CELLS + i; count += 1; }
        }
        count
    }
    fn all_lit(floor: i16) -> bool {
        for (eye: Eye) {
            if eye.cell / FLOOR_CELLS == floor && !eye.of_case && fresh[eye.cell % FLOOR_CELLS] == 0 { return false; }
        }
        true
    }
    fn ways_to_light(floor: i16) -> i16 {
        let count = find_mirrors(floor);
        let mut found = 0;
        for way in 0..1 << count {
            for i in 0..count {
                let was = glass[tried[i]];
                let half = was == Glass::HalfUp || was == Glass::HalfDown;
                glass[tried[i]] = mirror_kind(half, way >> i & 1 == 0);
            }
            follow_light(floor);
            if all_lit(floor) { found += 1; }
        }
        found
    }";

#[test]
fn every_floor_can_be_lit() {
    let opening = "
        set(Flag::LampBeaten); set(Flag::OrsolaUp);
        enter_area(Area::LampHouse, 7, 66, Dir::Up); wait(2);
        for floor in 0..3 { log(ways_to_light(floor) as i32); }
        for i in 0..3 { lamps.party[i] = cell_at(BRIDGE_X, 24 + i); }
        log(ways_to_light(SHADOW_FLOOR) as i32);
        for i in 0..3 { lamps.party[i] = -1; }
        log(ways_to_light(LAMP_FLOOR) as i32);
        set(Flag::CoatOff);
        enter_area(Area::LampHouse, 7, 66, Dir::Up); wait(2);
        log(ways_to_light(LAMP_FLOOR) as i32);";
    let mut machine = opens_with(Target::Pc, opening, TRY_ALL);
    let mut ways = Vec::new();
    for _ in 0..300 {
        machine.step([Pad(0); 2]).expect("it runs");
        ways.extend(machine.take_log());
    }
    // Without the half mirror the roof has light for one half of the city only.
    let ways: Vec<i32> = ways.iter().map(|way| way.parse().unwrap()).collect();
    assert_eq!(ways.len(), 6);
    assert!(ways[..4].iter().all(|way| *way > 0), "{ways:?}");
    assert_eq!(ways[4], 0, "both without the half mirror: {ways:?}");
    assert!(ways[5] > 0, "never both: {ways:?}");
}

/// Whoever talks to Orsola from the middle of the roof stands in the ray that she looks at.
#[test]
fn nobody_stands_in_the_light_that_orsola_judges() {
    let opening = "
        set(Flag::LampBeaten); set(Flag::OrsolaUp); set(Flag::CoatOff);
        enter_area(Area::LampHouse, 9, 11, Dir::Down); wait(2);
        for i in 0..3 { lamps.party[i] = -1; }
        light_both();
        // The ray goes to one side of the mirror in the middle.
        lamps.party[0] = cell_at(9, 11); lamps.party[1] = cell_at(4, 11);
        shine(LAMP_FLOOR); log((lamp_shines_on() == Lit::Both) as i32);
        step_out_of_the_light(); log((lamp_shines_on() == Lit::Both) as i32);";
    let light_both = "
    fn light_both() {
        let count = find_mirrors(LAMP_FLOOR);
        for way in 0..1 << count {
            for i in 0..count {
                let was = glass[tried[i]];
                glass[tried[i]] = mirror_kind(was == Glass::HalfUp || was == Glass::HalfDown, way >> i & 1 == 0);
            }
            follow_light(LAMP_FLOOR);
            if all_lit(LAMP_FLOOR) { return; }
        }
    }";
    let declarations = format!("{TRY_ALL}{light_both}");
    let mut machine = opens_with(Target::Pc, opening, &declarations);
    let mut told = Vec::new();
    for _ in 0..300 {
        machine.step([Pad(0); 2]).expect("it runs");
        told.extend(machine.take_log());
    }
    assert_eq!(told, ["0", "1"]);
}
