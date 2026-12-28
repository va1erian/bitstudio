//! The three debts that take the whole journey can be paid: the bell of Hearthrow, the flag on
//! the north face, and a throw that nobody has finished for a hundred years.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place, flag};
use super::chapter;

const FRAME: Place = Place(Area::Hearthrow, 25, 37);
const TACE: Place = Place(Area::Hearthrow, 30, 19);
const COINS: Place = Place(Area::LowHarbour, 30, 12);
const IDA: Place = Place(Area::House(28), 6, 7);
const GRAVE: Place = Place(Area::Mountains, 41, 21);
const RAVEN: Place = Place(Area::Hearthrow, 28, 27);
const STOOL: Place = Place(Area::House(4), 9, 7);

/// Chapter 9 after all cities have a light, or before the tower if `home` is false.
fn at_the_end(home: bool, stats: i32, opening: &str) -> Bot {
    chapter(&format!(
        "for flag in Flag {{ flags[flag] = flag as i16 <= Flag::VailComes as i16; }}
        flags[Flag::Never] = false; flags[Flag::StarHome] = {home};
        for i in 0..STATS * 3 {{ hero.stats[i] = {stats}; }}
        party.gold = 500; chapter = 9; {opening}"
    ))
}

/// Does something at a place, and says whether the flag is set after it.
fn sets(bot: &mut Bot, place: Place, towards: Button, name: &str) {
    bot.act_at(place, towards);
    assert!(bot.has(flag(name)), "{name}: {:?}", bot.state);
}

/// Before the end one learns what became of it.
#[test]
fn tace_knows_where_the_bell_is() {
    let mut bot = chapter(
        "for flag in Flag { flags[flag] = flag as i16 <= Flag::TaceSpoke as i16; }
        flags[Flag::Never] = false; for n in Flag::FiresOut as i16..Flag::LowSeen as i16 { flags[Flag.at(n, Flag::Never)] = false; }
        for n in Flag::HearthSeen as i16..Flag.len() { flags[Flag.at(n, Flag::Never)] = n <= Flag::TaceSpoke as i16; }
        chapter = 7; warp(Area::Hearthrow, 22, 37, Dir::Up);",
    );
    bot.act_at(TACE, Button::Down);
    assert!(!bot.has(flag("BellExplained")), "nobody has asked");
    bot.act_at(FRAME, Button::Up);
    sets(&mut bot, TACE, Button::Down, "BellExplained");
}

/// From the frame to the coins, to the forge, and back.
#[test]
fn hearthrow_gets_its_bell_back() {
    for home in [false, true] {
        let mut bot = at_the_end(
            home,
            11,
            "owe(Debt::Bell); warp(Area::LowHarbour, 30, 14, Dir::Up);",
        );
        sets(&mut bot, COINS, Button::Up, "CoinsTaken");
        let mut bot = at_the_end(
            home,
            11,
            "owe(Debt::Bell); set(Flag::CoinsTaken); warp(Area::Oster, 19, 38, Dir::Up);",
        );
        sets(&mut bot, IDA, Button::Up, "BellCast");
        let mut bot = at_the_end(
            home,
            11,
            "owe(Debt::Bell); set(Flag::BellCast); set(Flag::LetterRegretted); warp(Area::Hearthrow, 22, 37, Dir::Up);",
        );
        sets(&mut bot, FRAME, Button::Up, "BellHung");
        bot.act_at(FRAME, Button::Up);
        // Before everybody is awake nobody rings it.
        assert_eq!(bot.has(flag("BellRung")), home);
    }
}

/// Whoever cannot climb falls upwards.
#[test]
fn the_flag_gets_to_the_top() {
    for stats in [3, 18] {
        let mut bot = at_the_end(
            false,
            stats,
            "owe(Debt::Flag); settle(Debt::Flag); warp(Area::Mountains, 41, 22, Dir::Up);",
        );
        sets(&mut bot, GRAVE, Button::Up, "FlagOnTop");
        assert!(bot.is_at(GRAVE), "nobody comes down: {:?}", bot.state);
    }
}

/// With gold for the pot and without, and the stool at home.
#[test]
fn raven_finishes_his_throw() {
    for gold in [0, 500] {
        let mut bot = at_the_end(
            true,
            11,
            &format!("party.gold = {gold}; warp(Area::Hearthrow, 28, 28, Dir::Up);"),
        );
        sets(&mut bot, RAVEN, Button::Up, "RavenPlayed");
    }
    let mut bot = at_the_end(true, 11, "warp(Area::Village, 21, 17, Dir::Up);");
    bot.act_at(STOOL, Button::Up);
    assert!(bot.is_at(STOOL), "{:?}", bot.state);
}
