//! Chapter 6 can be played to its end in every way: Low Harbour, the ball in the house of its
//! Harbourmaster, and the voyage away from it.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{Area, Bot, Place, RUDDER, flag};
use super::{chapter, opens_with};

const ROOK: Place = Place(Area::LowHarbour, 22, 17);
const DOORKEEPER: Place = Place(Area::Saloon, 13, 11);
const GALLERY: Place = Place(Area::Saloon, 13, 7);
const OFFICE_DOOR: Place = Place(Area::Saloon, 9, 5);
const SAFE: Place = Place(Area::Saloon, 1, 4);
const HARBOURMASTER: Place = Place(Area::Saloon, 7, 5);
const FOURTH_HAT: Place = Place(Area::Saloon, 4, 20);
const LOG_BOOK: Place = Place(Area::Saloon, 25, 7);
const ADMIRAL: Place = Place(Area::Saloon, 26, 14);
const PLANK: Place = Place(Area::LowHarbour, 13, 4);

/// A party somewhere in the chapter, a few levels stronger than it would be: the bot only
/// strikes, and never heals. The test of the balance plays the fight as people do.
fn in_chapter(opening: &str) -> Bot {
    chapter(&format!(
        "for i in 0..3 {{ hero.xp[i] = 26000; hero.weapon[i] = Item::Sabre; hero.armor[i] = Item::PilotCoat; }}
        set(Flag::HasBoat); set(Flag::SeenFrostmark); chapter = 5; party.gold = 700; {opening}"
    ))
}

/// From the pier to the ball, and in.
fn go_to_the_ball(bot: &mut Bot) {
    bot.train();
    bot.act_at(ROOK, Button::Right);
    assert!(bot.has(flag("Invited")), "Rook has no invitations");
    bot.visit(Place(Area::Saloon, 14, 21));
}

/// Up the stairs, and through the auction to the safe, however often somebody is shown out.
fn go_to_the_safe(bot: &mut Bot) {
    bot.act_at(DOORKEEPER, Button::Up);
    bot.visit(GALLERY);
    assert!(bot.has(flag("AuctionHeld")), "nobody bids");
    bot.act_at(OFFICE_DOOR, Button::Left);
    while !bot.has(flag("SafeOpen")) {
        bot.act_at(SAFE, Button::Up);
    }
}

/// Beats the Harbourmaster, who throws the party out once for two hundred gold.
fn beat_her(bot: &mut Bot) {
    while !bot.has(flag("HarbourBeaten")) {
        bot.train();
        bot.act_at(HARBOURMASTER, Button::Left);
    }
    assert_eq!(bot.state.party, 3, "somebody is still at the ball");
}

/// Away with the boat, and back once Old Tam has let go of the rudder.
fn sail_north(bot: &mut Bot) {
    bot.act_at(PLANK, Button::Up);
    assert!(bot.has(flag("BookRead")), "nobody has read the book");
    bot.act_at(RUDDER, Button::Left);
    assert!(bot.has(flag("NorthSeen")), "she still pulls to the left");
    assert!(bot.is_at(PLANK), "{:?}", bot.state);
}

/// The whole chapter with one secret, by somebody who does not look at any usher.
#[test]
fn a_party_can_steal_the_book() {
    let mut bot = in_chapter("warp(Area::LowHarbour, 13, 4, Dir::Down);");
    go_to_the_ball(&mut bot);
    bot.act_at(FOURTH_HAT, Button::Up);
    assert!(bot.has(flag("SecretHat")), "there is no fourth hat");
    go_to_the_safe(&mut bot);
    beat_her(&mut bot);
    sail_north(&mut bot);
    assert!(bot.has(flag("WallTold")), "Nell does not know");
}

/// With all three numbers the safe opens for anybody.
#[test]
fn three_secrets_open_the_safe() {
    let mut bot = in_chapter(
        "hero.stats[2 * STATS + Stat::Mind as i16] = 3;
        set(Flag::Invited); warp(Area::LowHarbour, 21, 17, Dir::Up);",
    );
    bot.visit(Place(Area::Saloon, 14, 21));
    bot.act_at(FOURTH_HAT, Button::Up);
    bot.act_at(ADMIRAL, Button::Right);
    bot.act_at(DOORKEEPER, Button::Up);
    bot.visit(GALLERY);
    bot.act_at(LOG_BOOK, Button::Up);
    for secret in ["SecretHat", "SecretNumber", "SecretTalk"] {
        assert!(bot.has(flag(secret)), "{secret}");
    }
    bot.act_at(OFFICE_DOOR, Button::Left);
    bot.act_at(SAFE, Button::Up);
    assert!(bot.has(flag("SafeOpen")), "the safe wants to be asked");
}

/// The numbers a script logs, while the player says yes to everything, or no.
fn numbers(script: &str, wanted: usize, button: Button) -> Vec<i32> {
    let mut pc = opens_with(Target::Pc, script, "");
    let mut told = Vec::new();
    for frame in 0..30_000 {
        let mut pad = Pad(0);
        pad.set(button, frame % 8 < 3);
        pc.step_unseen([pad, Pad(0)]).expect("it runs");
        let lines = pc.take_log().into_iter();
        told.extend(lines.map(|line| line.parse::<i32>().expect("a number")));
        if told.len() >= wanted {
            return told;
        }
    }
    panic!("the story stands still after {told:?}");
}

/// The box comes to the party whether it bids or not, and it is owed for in both cases.
#[test]
fn nobody_leaves_the_auction_without_the_box() {
    let auction = "party.size = 3; ready(2); party.gold = 300; begin_ball(); lights_on();
        enter_area(Area::Saloon, 13, 7, Dir::Up); wait(2); auction();
        log(owes(Debt::Glove) as i32); log(party.gold as i32);";
    assert_eq!(numbers(auction, 2, Button::A), [1, 250]);
    assert_eq!(numbers(auction, 2, Button::B), [1, 300]);
}

/// Every hero can have every part, and does something in it, well or badly.
#[test]
fn every_casting_opens_the_office() {
    for luck in [3, 18] {
        for cast in ["0, 1, 2", "1, 2, 0", "2, 0, 1"] {
            let script = format!(
                "party.size = 3; ready(2); for i in 0..15 {{ hero.stats[i] = {luck}; }}
                let order: i16 = {}; ball.cast[Part::Dance] = order / 100;
                ball.cast[Part::Distract] = order / 10 % 10;
                ball.cast[Part::Safe] = order % 10; begin_ball(); lights_on();
                enter_area(Area::Saloon, 14, 22, Dir::Up); wait(2); evening_begins();
                log(ball.one_less as i32); log(is(Flag::SecretTalk) as i32);
                enter_area(Area::Saloon, 9, 5, Dir::Left); wait(2); who = person_at(8, 5);
                office_is_closed(); log(ball.office_open as i32); log(secrets_known() as i32);",
                cast.replace(", ", "").trim_start_matches('0')
            );
            let good = i32::from(luck == 18);
            let told = numbers(&script, 4, Button::A);
            assert_eq!(told, [1 - good, good, 1, 2 * good], "{cast} with {luck}");
        }
    }
}

/// What nobody told Nell stays with the Harbourmaster, and the boat sails all the same.
#[test]
fn one_may_leave_it_to_the_harbourmaster() {
    let script = "set(Flag::HarbourBeaten); lights_on();
        enter_area(Area::LowHarbour, 13, 4, Dir::Up); nell_at_the_plank();
        log(is(Flag::WallTold) as i32); log(is(Flag::LowDone) as i32);";
    assert_eq!(numbers(script, 2, Button::B), [0, 1]);
    assert_eq!(numbers(script, 2, Button::A), [1, 1]);
}

/// Whoever is shown out often enough is not seen any more.
#[test]
fn the_ushers_give_up() {
    let script = "party.size = 3; ready(2); begin_ball(); lights_on(); ball.caught = BLIND_AFTER;
        enter_area(Area::Saloon, 11, 17, Dir::Up); wait(2);
        for i in 0..USHERS { log(glances.count[i] as i32); }";
    assert_eq!(numbers(script, 4, Button::Left), [0; 4]);
}

/// Low Harbour opens when both cities before it are done, whichever was the first.
#[test]
fn the_boat_sails_there_after_both_cities() {
    let sails = "log(sails_to(Harbour::LowHarbour as i16) as i32);";
    for (first, second) in [("OsterDone", "LetterRead"), ("LetterRead", "OsterDone")] {
        let script = format!("{sails} set(Flag::{first}); {sails} set(Flag::{second}); {sails}");
        assert_eq!(numbers(&script, 3, Button::A), [0, 0, 1], "{first} first");
    }
}

/// Whoever believes everything wins from the cousin of Rook, too, sooner or later.
#[test]
fn cormorant_loses_his_die() {
    let script = "party.size = 3; ready(2); party.gold = 9000; house = CORMORANTS; lights_on();
        enter_area(Area::Cabin, 6, 8, Dir::Up); wait(2);
        while !is(Flag::CormorantBeaten) { cormorant(); } log(is(Flag::CormorantBeaten) as i32);";
    assert_eq!(numbers(script, 1, Button::A), [1]);
}

/// Whoever stands where an usher looks is shown out, and comes in again by the kitchen.
#[test]
fn an_usher_shows_the_way_to_the_kitchen() {
    let mut bot = in_chapter("begin_ball(); warp(Area::Saloon, 18, 17, Dir::Up);");
    bot.go_on();
    bot.wait(300);
    bot.go_on();
    assert!(bot.is_at(Place(Area::Saloon, 26, 22)), "{:?}", bot.state);
}

/// How many of `FRAMES` come too late while the leader goes to and fro at the ball. A hat moves
/// in every frame of the game, so two pictures alike are one that came too late.
fn late_at_the_ball(target: Target) -> u32 {
    let opening = "party.size = 3; ready(2); begin_ball(); lights_on();
        enter_area(Area::Saloon, 14, 19, Dir::Up);";
    // Nobody is shown out, so that the walk goes on.
    let ticker = "let mut beats: i16 = 0;
        system tick_away {
            ball.doubt = 1;
            beats = (beats + 1) & 7;
            screen.draw(HEROES, 0, 100 + beats * 4, 8, 0);
        }";
    let mut machine = opens_with(target, opening, ticker);
    // The first frames draw the whole place.
    for _ in 0..120 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    let mut before = Vec::new();
    let mut late = 0;
    for frame in 0..FRAMES {
        let mut pad = Pad(0);
        let way = [Button::Left, Button::Right][(frame / 80 % 2) as usize];
        pad.set(way, true);
        machine.step([pad, Pad(0)]).expect("it runs");
        late += u32::from(machine.picture() == before);
        before = machine.picture().to_vec();
    }
    late
}

const FRAMES: u32 = 800;

/// With dancers, ushers and what these see, there is more to do than anywhere else on foot.
#[test]
fn the_ball_goes_on_in_time() {
    for (target, most) in [(Target::MegaDrive, FRAMES / 20), (Target::Snes, FRAMES / 5)] {
        let late = late_at_the_ball(target);
        assert!(late <= most, "{}: {late} are late", target.title());
    }
}
