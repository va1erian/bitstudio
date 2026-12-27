//! Chapter 8, the Long Night, can be played to its end, whatever was paid back before it and
//! however it goes at the gate, at the door and with the lantern.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place, flag};
use super::{chapter, chapter_with};

pub const CAPTAIN: Place = Place(Area::Village, 22, 15);
pub const BEFORE_THE_KING: Place = Place(Area::Castle, 10, 17);
pub const PAGE: Place = Place(Area::Castle, 2, 16);
pub const GUILDS: Place = Place(Area::Castle, 5, 16);
pub const TABLE: Place = Place(Area::Castle, 4, 19);
pub const DOOR: Place = Place(Area::Mountains, 14, 21);
pub const KILN: Place = Place(Area::EastRoad, 37, 19);
pub const BOWL: Place = Place(Area::TollBridge, 22, 11);
pub const ROAD_SHRINE: Place = Place(Area::GateRoad, 23, 12);
const PIER: Place = Place(Area::Landing, 15, 12);
pub const BRAZIER: Place = Place(Area::Village, 21, 15);
const PIER_WITH_VAIL: Place = Place(Area::Landing, 15, 21);

/// The beginning of the chapter, for a party as strong as people are by then.
fn that_night(before: &str) -> Bot {
    in_the_night(&format!("{before} long_night();"))
}

/// The same somewhere in it.
fn in_the_night(opening: &str) -> Bot {
    let mut bot = chapter(&format!(
        "for i in 0..3 {{ hero.xp[i] = 9000; hero.weapon[i] = Item::Sabre; hero.armor[i] = Item::PilotCoat; }}
        for i in 0..5 {{ hero.stats[i] = 14; }}
        set(Flag::HasBoat); set(Flag::FlameBack); set(Flag::NewsHeard); city.greeted = true; city.warned = true;
        party.gold = 700; {opening}"
    ));
    bot.go_on();
    bot.train();
    bot
}

fn passes(bot: &Bot, name: &str) {
    assert!(bot.has(flag(name)), "{name}: {:?}", bot.state);
}

/// From the first of the foes to the king, and on to Lyra.
fn hold_the_gate(bot: &mut Bot) {
    while !bot.has(flag("GateHeld")) {
        // The captain asks whether he is ready, wherever they stand.
        let (x, y) = bot.cell();
        bot.act_at(Place(Area::Village, x, y), Button::Right);
    }
    bot.act_at(BEFORE_THE_KING, Button::Left);
    passes(bot, "ClothOff");
}

fn read_the_page(bot: &mut Bot) {
    bot.act_at(PAGE, Button::Up);
    bot.act_at(GUILDS, Button::Up);
    bot.act_at(TABLE, Button::Up);
    passes(bot, "ContractRead");
}

/// Up the trail to the door and, through all that is said there, to the shrine.
fn knock(bot: &mut Bot) {
    bot.act_at(DOOR, Button::Up);
    passes(bot, "DoorOpened");
    passes(bot, "PageTorn");
}

fn come_home(bot: &mut Bot) {
    bot.act_at(BRAZIER, Button::Up);
    passes(bot, "Relit");
    assert_eq!(bot.state.party, 3, "somebody is still away");
}

#[test]
fn the_long_night_has_an_end() {
    let mut bot = that_night("");
    bot.act_at(CAPTAIN, Button::Down);
    passes(&bot, "CameHome");
    hold_the_gate(&mut bot);
    read_the_page(&mut bot);
    passes(&bot, "SchoolLetters");
    knock(&mut bot);
    assert!(!bot.has(flag("WaitedAtDoor")), "he has talked all the time");
    for (fire, lit) in [
        (KILN, "KilnLit"),
        (BOWL, "BridgeLit"),
        (ROAD_SHRINE, "RoadLit"),
    ] {
        bot.act_at(fire, Button::Up);
        passes(&bot, lit);
    }
    bot.act_at(PIER, Button::Left);
    passes(&bot, "PierLit");
    come_home(&mut bot);
}

/// Whoever says nothing at the door is thanked for it. One fire on the way is enough.
#[test]
fn silence_is_an_answer() {
    let mut bot =
        in_the_night("set(Flag::FiresOut); alone = 2; warp(Area::Mountains, 14, 21, Dir::Down);");
    bot.tap(Button::Up);
    bot.tap(Button::A);
    // What the voice says is read, and what Finn says; then the hands are still.
    for _ in 0..2 {
        bot.wait(250);
        bot.tap(Button::A);
    }
    bot.wait(700);
    bot.go_on();
    passes(&bot, "WaitedAtDoor");
    bot.act_at(BOWL, Button::Up);
    come_home(&mut bot);
    for fire in ["KilnLit", "RoadLit", "PierLit"] {
        assert!(!bot.has(flag(fire)), "{fire}");
    }
}

/// The gate can fall, and the street behind it; in the square nobody loses.
#[test]
fn a_weak_party_holds_the_square() {
    let mut bot = in_the_night(
        "for i in 0..3 { hero.xp[i] = 0; } hero.most_hp[0] = 30; set(Flag::FiresOut); set(Flag::CameHome);
        alone = 0; warp(Area::Village, 21, 32, Dir::Down); run(to_the_gate);",
    );
    hold_the_gate(&mut bot);
    assert!(
        !bot.has(flag("GateNeverFell")),
        "thirty points of health held it"
    );
    read_the_page(&mut bot);
}

/// The dice say how the page is read, and not whether.
#[test]
fn a_page_can_be_read_with_a_finger() {
    let mut bot = in_the_night(
        "hero.stats[STATS + Stat::Mind as i16] = 3; set(Flag::FiresOut); set(Flag::GateHeld);
        set(Flag::ClothOff); run(lyra_reads);",
    );
    // In another order nothing happens, and nothing is lost.
    bot.act_at(TABLE, Button::Up);
    assert!(
        !bot.has(flag("ContractRead")),
        "she began with the last line"
    );
    read_the_page(&mut bot);
}

/// When the lantern goes out, it burns again at the last fire that was lit.
#[test]
fn the_lantern_comes_back_to_the_last_fire() {
    let mut bot = in_the_night(
        "set(Flag::FiresOut); set(Flag::PageTorn); set(Flag::KilnLit);
        lantern = 3; warp(Area::TollBridge, 34, 12, Dir::Left);",
    );
    for _ in 0..4 {
        bot.tap(Button::Left);
        bot.wait(8);
    }
    bot.go_on();
    assert!(bot.is_at(KILN), "{:?}", bot.state);
    bot.act_at(BOWL, Button::Up);
    come_home(&mut bot);
}

/// At home nobody leaves before the night is over, and nobody is shut in.
#[test]
fn each_of_them_stays_where_they_are_needed() {
    let mut bot = that_night("");
    // Up into the mountains, which the three do not need tonight.
    bot.visit(Place(Area::GateRoad, 29, 2));
    bot.tap(Button::Up);
    bot.tap(Button::Up);
    bot.go_on();
    assert_eq!(bot.state.area, Area::GateRoad);
    bot.visit(CAPTAIN);
}

/// Whoever is saved while only one of the three is awake goes on as that one.
#[test]
fn each_of_them_can_be_saved_alone() {
    let saved = |alone: i32, crystal: i32, flags: &str| {
        in_the_night(&format!(
            "set(Flag::FiresOut); set(Flag::CameHome); {flags} alone = {alone}; crystal = {crystal};
            keep(1, {crystal}); alone = -1; crystal = 0; flags[Flag::FiresOut as i16] = false;
            recall(1); go_on();"
        ))
    };
    let mut bran = saved(0, 0, "set(Flag::GateHeld);");
    assert!(matches!(bran.state.area, Area::House(_)));
    bran.act_at(BEFORE_THE_KING, Button::Left);
    passes(&bran, "ClothOff");
    let mut lyra = saved(1, 4, "set(Flag::GateHeld); set(Flag::ClothOff);");
    assert_eq!(lyra.state.area, Area::Castle);
    read_the_page(&mut lyra);
    let mut finn = saved(
        2,
        3,
        "set(Flag::GateHeld); set(Flag::ClothOff); set(Flag::ContractRead);",
    );
    assert_eq!(finn.state.area, Area::Mountains);
    knock(&mut finn);
}

/// After a lost fight on the way home they wake at the last fire, and can go on.
#[test]
fn whoever_falls_that_night_wakes_at_the_last_fire() {
    let mut bot = in_the_night(
        "set(Flag::FiresOut); set(Flag::PageTorn); set(Flag::KilnLit);
        enter_area(Area::TollBridge, 34, 12, Dir::Left); lights_on();
        for i in 0..3 { hero.hp[i] = 1; }
        if !fight(Group::Ashes) { fall_asleep(); }",
    );
    assert!(bot.is_at(KILN), "{:?}", bot.state);
    bot.act_at(BOWL, Button::Up);
    come_home(&mut bot);
}

/// Mister Vail tears up what the party has signed, and the story still knows that it has.
#[test]
fn torn_receipts_are_remembered() {
    for (receipts, torn) in [(0, false), (3, true)] {
        let mut bot = that_night(&format!("receipts = {receipts};"));
        bot.act_at(PIER_WITH_VAIL, Button::Up);
        assert_eq!(bot.has(flag("ReceiptsTorn")), torn, "{receipts} receipts");
    }
}

/// Most ways are closed that night, and somebody says so at the door. A story that has already
/// made it dark goes on instead: nobody would light the place again that it has left.
#[test]
fn no_story_ends_in_the_dark_before_a_closed_way() {
    let ways = [
        ("LowHarbour", "13, 4", Area::LowHarbour),
        ("Haven", "15, 24", Area::Haven),
        ("Hearthrow", "21, 8", Area::Hearthrow),
        ("Mountains", "22, 40", Area::Mountains),
    ];
    let night = "set(Flag::FiresOut); warp(Area::Village, 21, 20, Dir::Down); run(leaves);";
    for (name, cell, area) in ways {
        for (before, goes) in [("fade_out();", true), ("", false)] {
            let leaves = format!("{before} warp(Area::{name}, {cell}, Dir::Down);");
            let mut bot = chapter_with(night, &format!("fn leaves() {{ {leaves} }}"));
            bot.go_on();
            bot.wait(60);
            let there = if goes { area } else { Area::Village };
            assert_eq!(bot.state.area, there, "{leaves}");
            assert!(!bot.is_dark(), "{leaves} {:?}", bot.state);
        }
    }
}
