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
